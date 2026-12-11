//! The display code of every error of the crate (#803), checked by
//! [`assert_error_codes`](crate::assert_error_codes).

use crate::assert_error_codes;
use crate::envelope::EnvelopeError;
use crate::eos::EosError;
use crate::giants::GiantError;
use crate::radiation::gases::UnknownGas;
use crate::relief::spectrum::OctavesOutOfRange;
use crate::stellar::StellarError;
use crate::structure::StructureError;
use crate::units::{
    Dex, EarthMass, Fraction, FractionOutOfRange, Gyr, Kelvin, Metre, Pascal, SolarMass,
};

#[test]
fn every_stellar_error_displays_its_code() {
    assert_error_codes!(StellarError {
        StellarError::MassOutOfRange(_)
            => StellarError::MassOutOfRange(SolarMass(9.0))
            => "science.stellar.mass-out-of-range: mass=9, min=0.08, max=8",
        StellarError::MetallicityOutOfRange(_)
            => StellarError::MetallicityOutOfRange(Dex(2.0))
            => "science.stellar.metallicity-out-of-range: metallicity=2, min=-1, max=0.5",
        StellarError::BeforeZams { .. }
            => StellarError::BeforeZams { zams: Gyr(0.1) }
            => "science.stellar.before-zams: zams=0.1",
        StellarError::AfterTams { .. }
            => StellarError::AfterTams { tams: Gyr(10.5) }
            => "science.stellar.after-tams: tams=10.5",
    });
}

#[test]
fn every_eos_error_displays_its_code() {
    assert_error_codes!(EosError {
        EosError::OutOfRange { .. }
            => EosError::OutOfRange { pressure: Pascal(-1.0) }
            => "science.eos.out-of-range: pressure=-1",
        EosError::NoConvergence
            => EosError::NoConvergence
            => "science.eos.no-convergence",
        EosError::TemperatureOutOfRange { .. }
            => EosError::TemperatureOutOfRange { temperature: Kelvin(5000.0) }
            => "science.eos.temperature-out-of-range: temperature=5000",
    });
}

#[test]
fn every_structure_error_displays_its_code() {
    assert_error_codes!(StructureError {
        StructureError::NoMass => StructureError::NoMass => "science.structure.no-mass",
        StructureError::NotFinite => StructureError::NotFinite => "science.structure.not-finite",
        StructureError::NoConvergence
            => StructureError::NoConvergence
            => "science.structure.no-convergence",
        StructureError::Eos(_)
            => StructureError::Eos(EosError::NoConvergence)
            => "science.eos.no-convergence",
    });
}

#[test]
fn every_table_error_displays_its_code() {
    assert_error_codes!(EnvelopeError {
        EnvelopeError::OutOfTable { .. }
            => EnvelopeError::OutOfTable {
                mass: EarthMass(5.5),
                envelope: Fraction::new(0.25).unwrap(),
            }
            => "science.envelope.out-of-table: mass=5.5, envelope=0.25",
    });
    assert_error_codes!(GiantError {
        GiantError::OutOfTable { .. }
            => GiantError::OutOfTable { mass: EarthMass(20.0), core: EarthMass(25.0) }
            => "science.giant.out-of-table: mass=20, core=25",
    });
    assert_error_codes!(FractionOutOfRange {
        FractionOutOfRange(_)
            => FractionOutOfRange(1.5)
            => "science.units.fraction-out-of-range: value=1.5",
    });
    assert_error_codes!(OctavesOutOfRange {
        OctavesOutOfRange { .. }
            => OctavesOutOfRange { longest: Metre(1.0), cell: Metre(0.0) }
            => "science.spectrum.octaves-out-of-range: longest=1, cell=0",
    });
    assert_error_codes!(UnknownGas {
        UnknownGas(_)
            => UnknownGas("xe".into())
            => "science.gases.unknown-gas: gas=xe",
    });
}
