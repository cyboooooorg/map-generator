//! The error type of the system engine.

use science::stellar::{MAX_MASS, MAX_METALLICITY, MIN_MASS, MIN_METALLICITY, StellarError};
use science::units::{Dex, Gyr, SolarMass};
use std::fmt;
use timeline::{ContractError, Designation};

use crate::ArchetypeId;
use crate::planet::InteriorError;

/// Why the system engine cannot compute a system. Codes with parameters,
/// in the style of [`ContractError`]. More variants arrive with the
/// planet model, hence `non_exhaustive`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum SystemError {
    /// A violation of the timeline contract.
    Contract(ContractError),
    /// An asked input is NaN, which no range can place. `input` is the
    /// name of the command-line flag: `present`, `host-mass` or
    /// `metallicity`. Infinities are not NaN and give the range errors.
    NotANumber { input: &'static str },
    /// A host star outside the tables (0.08-8 M☉; above 8 see #615).
    HostMassOutOfRange { mass: SolarMass },
    /// A host metallicity outside the tables.
    MetallicityOutOfRange { metallicity: Dex },
    /// The present date is before the host reaches the main sequence.
    PresentBeforeZams { present: Gyr, zams: Gyr },
    /// The present date is after the host's life (`end` is the lesser of
    /// its life and 13.8 Gyr).
    PresentAfterLife { present: Gyr, end: Gyr },
    /// A stellar error that carries no present date (`BeforeZams`,
    /// `AfterTams`), kept as is by the `From<StellarError>` conversion.
    Stellar(StellarError),
    /// An asked archetype does not fit in the system, or none of its
    /// tries ended a class it keeps (`archetype::kept_classes`).
    NoRoom { archetype: ArchetypeId },
    /// An asked archetype names a host that disagrees with the others.
    IncompatibleHost { archetype: ArchetypeId },
    /// An asked archetype is not known.
    UnknownArchetype { archetype: ArchetypeId },
    /// An asked moon archetype cannot last round its host: the host did
    /// not end a giant (an ice giant for a captured moon), or the moon
    /// lies past the reach, inside the Roche limit or above the tidal
    /// bound (#1095).
    AskedMoonLost { archetype: ArchetypeId },
    /// The request is a single body, which the system draw does not draw.
    BodyRequestNotDrawn,
    /// The request asks more planets than a system can hold.
    TooManyPlanets { count: u64 },
    /// The planet chain could not compute a planet.
    Planet(InteriorError),
    /// A chain kept by the draw was adopted into the trace a second time.
    ChainAdoptedTwice,
    /// A chain kept by the draw reached the model without being adopted
    /// into the trace, or its adoption was refused; or a planet asked at
    /// a date ([`crate::planet_at`]) whose placement carries no chain.
    ChainNeverAdopted,
    /// A body asked at a date ([`crate::planet_at`]) that is not a planet
    /// of the system: the star, a moon (#1527) or no body of the draw.
    NotAPlanet { body: Designation },
    /// A keyframe threshold of [`crate::marked_dates`] that is NaN, zero or
    /// negative (infinity is allowed: it never marks): `threshold` is `flux`, `xuv`, `chord` or `fluence`.
    ThresholdOutOfRange { threshold: &'static str },
    /// A planet without an envelope placed by a classifier that kept no
    /// planet chain: only the chain has the structure its tides brake.
    SpinWithoutChain,
}

impl fmt::Display for SystemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Contract(error) => write!(f, "{error}"),
            Self::NotANumber { input } => write!(f, "system.not-a-number: input={input}"),
            Self::HostMassOutOfRange { mass } => write!(
                f,
                "system.host-mass-out-of-range: mass={}, min={}, max={}, above=#615",
                mass.0, MIN_MASS.0, MAX_MASS.0
            ),
            Self::MetallicityOutOfRange { metallicity } => write!(
                f,
                "system.metallicity-out-of-range: metallicity={}, min={}, max={}",
                metallicity.0, MIN_METALLICITY.0, MAX_METALLICITY.0
            ),
            Self::PresentBeforeZams { present, zams } => write!(
                f,
                "system.present-before-zams: present={}, zams={}",
                present.0, zams.0
            ),
            Self::PresentAfterLife { present, end } => write!(
                f,
                "system.present-after-life: present={}, end={}",
                present.0, end.0
            ),
            Self::Stellar(error) => write!(f, "{error}"),
            Self::NoRoom { archetype } => {
                write!(f, "system.no-room: archetype={}", archetype.0.as_str())
            }
            Self::IncompatibleHost { archetype } => write!(
                f,
                "system.incompatible-host: archetype={}",
                archetype.0.as_str()
            ),
            Self::UnknownArchetype { archetype } => write!(
                f,
                "system.unknown-archetype: archetype={}",
                archetype.0.as_str()
            ),
            Self::AskedMoonLost { archetype } => write!(
                f,
                "system.asked-moon-lost: archetype={}",
                archetype.0.as_str()
            ),
            Self::BodyRequestNotDrawn => write!(f, "system.body-request-not-drawn"),
            Self::TooManyPlanets { count } => write!(f, "system.too-many-planets: count={count}"),
            Self::Planet(error) => write!(f, "{error}"),
            Self::ChainAdoptedTwice => write!(f, "system.chain-adopted-twice"),
            Self::ChainNeverAdopted => write!(f, "system.chain-never-adopted"),
            Self::NotAPlanet { body } => write!(f, "system.not-a-planet: body={body}"),
            Self::ThresholdOutOfRange { threshold } => write!(
                f,
                "system.keyframes.threshold-out-of-range: threshold={threshold}"
            ),
            Self::SpinWithoutChain => write!(f, "system.spin-without-chain"),
        }
    }
}

impl std::error::Error for SystemError {}

impl From<ContractError> for SystemError {
    fn from(error: ContractError) -> Self {
        Self::Contract(error)
    }
}

impl From<StellarError> for SystemError {
    fn from(error: StellarError) -> Self {
        match error {
            StellarError::MassOutOfRange(mass) => Self::HostMassOutOfRange { mass },
            StellarError::MetallicityOutOfRange(metallicity) => {
                Self::MetallicityOutOfRange { metallicity }
            }
            other => Self::Stellar(other),
        }
    }
}

impl From<InteriorError> for SystemError {
    fn from(error: InteriorError) -> Self {
        Self::Planet(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use science::assert_error_codes;
    use science::envelope::EnvelopeError;
    use science::eos::EosError;
    use science::giants::GiantError;
    use science::radiation::gases::UnknownGas;
    use science::structure::StructureError;
    use science::units::{EarthMass, Fraction, FractionOutOfRange};
    use timeline::Code;

    #[test]
    fn every_variant_displays_its_code() {
        let archetype = || ArchetypeId(Code::of("hot-jupiter"));
        assert_error_codes!(SystemError {
            SystemError::Contract(_)
                => SystemError::Contract(ContractError::NoSource)
                => "contract.no-source",
            SystemError::NotANumber { .. }
                => SystemError::NotANumber { input: "present" }
                => "system.not-a-number: input=present",
            SystemError::HostMassOutOfRange { .. }
                => SystemError::HostMassOutOfRange { mass: SolarMass(9.0) }
                => "system.host-mass-out-of-range: mass=9, min=0.08, max=8, above=#615",
            SystemError::MetallicityOutOfRange { .. }
                => SystemError::MetallicityOutOfRange { metallicity: Dex(2.0) }
                => "system.metallicity-out-of-range: metallicity=2, min=-1, max=0.5",
            SystemError::PresentBeforeZams { .. }
                => SystemError::PresentBeforeZams { present: Gyr(0.01), zams: Gyr(0.1) }
                => "system.present-before-zams: present=0.01, zams=0.1",
            SystemError::PresentAfterLife { .. }
                => SystemError::PresentAfterLife { present: Gyr(14.0), end: Gyr(13.8) }
                => "system.present-after-life: present=14, end=13.8",
            SystemError::Stellar(_)
                => SystemError::Stellar(StellarError::BeforeZams { zams: Gyr(0.1) })
                => "science.stellar.before-zams: zams=0.1",
            SystemError::NoRoom { .. }
                => SystemError::NoRoom { archetype: archetype() }
                => "system.no-room: archetype=hot-jupiter",
            SystemError::IncompatibleHost { .. }
                => SystemError::IncompatibleHost { archetype: archetype() }
                => "system.incompatible-host: archetype=hot-jupiter",
            SystemError::UnknownArchetype { .. }
                => SystemError::UnknownArchetype { archetype: archetype() }
                => "system.unknown-archetype: archetype=hot-jupiter",
            SystemError::AskedMoonLost { .. }
                => SystemError::AskedMoonLost { archetype: ArchetypeId(Code::of("io-like")) }
                => "system.asked-moon-lost: archetype=io-like",
            SystemError::BodyRequestNotDrawn
                => SystemError::BodyRequestNotDrawn
                => "system.body-request-not-drawn",
            SystemError::TooManyPlanets { .. }
                => SystemError::TooManyPlanets { count: 40 }
                => "system.too-many-planets: count=40",
            SystemError::Planet(_)
                => SystemError::Planet(InteriorError::NoEnvelope)
                => "system.interior.no-envelope",
            SystemError::ChainAdoptedTwice
                => SystemError::ChainAdoptedTwice
                => "system.chain-adopted-twice",
            SystemError::ChainNeverAdopted
                => SystemError::ChainNeverAdopted
                => "system.chain-never-adopted",
            SystemError::NotAPlanet { .. }
                => SystemError::NotAPlanet {
                    body: Designation::planet(timeline::SystemNumber::MIN, 1).unwrap(),
                }
                => "system.not-a-planet: body=MGS 10000 c",
            SystemError::ThresholdOutOfRange { .. }
                => SystemError::ThresholdOutOfRange { threshold: "flux" }
                => "system.keyframes.threshold-out-of-range: threshold=flux",
            SystemError::SpinWithoutChain
                => SystemError::SpinWithoutChain
                => "system.spin-without-chain",
        });
    }

    #[test]
    fn every_interior_variant_displays_its_code() {
        assert_error_codes!(InteriorError {
            InteriorError::Contract(_)
                => InteriorError::Contract(ContractError::NoSource)
                => "contract.no-source",
            InteriorError::Structure(_)
                => InteriorError::Structure(StructureError::NoMass)
                => "science.structure.no-mass",
            InteriorError::Eos(_)
                => InteriorError::Eos(EosError::NoConvergence)
                => "science.eos.no-convergence",
            InteriorError::NotAFraction(_)
                => InteriorError::NotAFraction(FractionOutOfRange(1.5))
                => "science.units.fraction-out-of-range: value=1.5",
            InteriorError::NoHeavyMassRange(_)
                => InteriorError::NoHeavyMassRange(400.0)
                => "system.interior.no-heavy-mass-range: mass=400",
            InteriorError::NoEnvelope
                => InteriorError::NoEnvelope
                => "system.interior.no-envelope",
            InteriorError::Giant(_)
                => InteriorError::Giant(GiantError::OutOfTable {
                    mass: EarthMass(20.0),
                    core: EarthMass(25.0),
                })
                => "science.giant.out-of-table: mass=20, core=25",
            InteriorError::Envelope(_)
                => InteriorError::Envelope(EnvelopeError::OutOfTable {
                    mass: EarthMass(5.5),
                    envelope: Fraction::new(0.25).unwrap(),
                })
                => "science.envelope.out-of-table: mass=5.5, envelope=0.25",
            InteriorError::Stellar(_)
                => InteriorError::Stellar(StellarError::AfterTams { tams: Gyr(10.5) })
                => "science.stellar.after-tams: tams=10.5",
            InteriorError::ThresholdUnbracketed { .. }
                => InteriorError::ThresholdUnbracketed { turning: "free" }
                => "system.interior.threshold-unbracketed: turning=free",
            InteriorError::ClimateOutOfRange { .. }
                => InteriorError::ClimateOutOfRange {
                    quantity: "surface-temperature",
                    value: f64::NAN,
                }
                => "system.climate.out-of-range: quantity=surface-temperature, value=NaN",
            InteriorError::UnknownGas(_)
                => InteriorError::UnknownGas(UnknownGas("xe".into()))
                => "science.gases.unknown-gas: gas=xe",
        });
    }

    #[test]
    fn errors_convert() {
        assert_eq!(
            SystemError::from(StellarError::MassOutOfRange(SolarMass(9.0))),
            SystemError::HostMassOutOfRange {
                mass: SolarMass(9.0)
            }
        );
        assert_eq!(
            SystemError::from(StellarError::MetallicityOutOfRange(Dex(2.0))),
            SystemError::MetallicityOutOfRange {
                metallicity: Dex(2.0)
            }
        );
        let before = StellarError::BeforeZams { zams: Gyr(0.1) };
        assert_eq!(SystemError::from(before), SystemError::Stellar(before));
        assert_eq!(
            SystemError::from(ContractError::NoSource),
            SystemError::Contract(ContractError::NoSource)
        );
        assert_eq!(
            SystemError::from(InteriorError::NoEnvelope),
            SystemError::Planet(InteriorError::NoEnvelope)
        );
    }
}
