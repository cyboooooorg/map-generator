//! The gases of an atmosphere: their partial pressures, their weights,
//! molar masses and heat capacities.

use crate::units::{Bar, Kelvin};

pub mod heat_capacity;

use heat_capacity::{HeatGas, molar_heat_capacity};

/// Partial pressures of the gases at the surface, bar: each gas's share
/// of the moles times the pressure, `p_i = x_i p` (Dalton's law), so
/// that `p_i / p` is its mole fraction. The column and the shortwave
/// budget read them so (the column's mean molar mass is `Σ p_i M_i / p`).
/// The surface's laws (`crate::surface`: `condense`, `liquid`, `frost`,
/// `cold_trapped`) take [`Weights`] and convert inside, and an air kept
/// as the weights of its gases is read through
/// [`Weights::partial_pressures`] (issue #749).
///
/// A negative or NaN part, as a caller's rounding leaves, counts as none
/// ([`PartialPressures::total`]), as the legacy `max(0.0)` does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PartialPressures {
    /// Nitrogen, bar.
    pub n2: f64,
    /// Carbon dioxide, bar.
    pub co2: f64,
    /// Water vapour, bar.
    pub h2o: f64,
    /// Methane, bar.
    pub ch4: f64,
    /// Ammonia, bar.
    pub nh3: f64,
    /// Sulphur dioxide, bar.
    pub so2: f64,
    /// Oxygen, bar.
    pub o2: f64,
    /// Argon, bar: it absorbs nothing the column counts, weighs, scatters
    /// and broadens the lines as air does (a departure,
    /// `docs/science/radiative-transfer.md`), and has a monatomic gas's
    /// heat capacity.
    pub ar: f64,
}

impl PartialPressures {
    /// Surface pressure, bar: the sum of the partial pressures, each
    /// clamped at zero (a NaN part counts as zero).
    pub fn total(&self) -> f64 {
        [
            self.n2, self.co2, self.h2o, self.ch4, self.nh3, self.so2, self.o2, self.ar,
        ]
        .into_iter()
        .map(|p| if p > 0.0 { p } else { 0.0 })
        .sum()
    }

    /// The dry gases' partial pressures, each clamped at zero (a NaN part
    /// counts as none), with their molar masses, in the order N₂, CO₂,
    /// CH₄, NH₃, SO₂, O₂, Ar (as [`Weights`]'s): the air without its
    /// vapour. The transport properties read it (`crate::transport`).
    pub(crate) fn dry(&self) -> [(f64, f64); 7] {
        let part = |p: f64| if p > 0.0 { p } else { 0.0 };
        [
            (part(self.n2), N2_MOLAR_MASS),
            (part(self.co2), CO2_MOLAR_MASS),
            (part(self.ch4), CH4_MOLAR_MASS),
            (part(self.nh3), NH3_MOLAR_MASS),
            (part(self.so2), SO2_MOLAR_MASS),
            (part(self.o2), O2_MOLAR_MASS),
            (part(self.ar), AR_MOLAR_MASS),
        ]
    }

    /// The weights of the air whose partial pressures are `self`, the
    /// inverse of [`Weights::partial_pressures`]: each dry gas's share of
    /// the dry air's mass times the dry air's pressure,
    ///
    /// ```text
    /// w_i = p_i M_i / M̄,   M̄ = Σ_j p_j M_j / Σ_j p_j,
    /// ```
    ///
    /// the sums over the dry gases (all but water). A definition, as
    /// [`Weights::partial_pressures`]: the mass of a gas is its moles
    /// times its molar mass. The way a measured air, given by its shares
    /// by volume, becomes an air as the system keeps it. The vapour `h2o`
    /// passes through; a negative or NaN part counts as none.
    pub fn weights(&self) -> Weights {
        let dry = self.dry();
        let pressure: f64 = dry.iter().map(|(p, _)| p).sum();
        let mass: f64 = dry.iter().map(|(p, m)| p * m).sum();
        let w = |(p, m): (f64, f64)| {
            if mass > 0.0 {
                p * m / mass * pressure
            } else {
                0.0
            }
        };
        Weights {
            n2: w(dry[0]),
            co2: w(dry[1]),
            h2o: self.h2o,
            ch4: w(dry[2]),
            nh3: w(dry[3]),
            so2: w(dry[4]),
            o2: w(dry[5]),
            ar: w(dry[6]),
        }
    }

    /// Mean molar mass of the air, vapour included, kg/mol:
    /// `M̄ = Σ p_i M_i / p`, a definition (the mass of a gas is its moles
    /// times its molar mass); nitrogen's when the air holds nothing. A
    /// negative or NaN part counts as none. The column's levels read it
    /// (`spectrum::Level::molar_mass_kg`), and so does the diffusion of
    /// the energy balance (`energy_balance::diffusion`).
    pub fn molar_mass(&self) -> f64 {
        let p = self.total();
        if p <= 0.0 {
            return N2_MOLAR_MASS;
        }
        (self.n2.max(0.0) * N2_MOLAR_MASS
            + self.co2.max(0.0) * CO2_MOLAR_MASS
            + self.h2o.max(0.0) * H2O_MOLAR_MASS
            + self.ch4.max(0.0) * CH4_MOLAR_MASS
            + self.nh3.max(0.0) * NH3_MOLAR_MASS
            + self.so2.max(0.0) * SO2_MOLAR_MASS
            + self.o2.max(0.0) * O2_MOLAR_MASS
            + self.ar.max(0.0) * AR_MOLAR_MASS)
            / p
    }

    /// Specific heat capacity of the dry air at `temperature`, J kg⁻¹
    /// K⁻¹: the molar heat capacity of its gases without the vapour
    /// ([`PartialPressures::dry_molar_heat_capacity`]) over their mean
    /// molar mass ([`PartialPressures::molar_mass`] without the vapour).
    /// Earth's dry air gets about 1004 at 288 and at 298.15 K
    /// (`crate::balance::EARTH_DRY_AIR`); pure CO₂ 735 at 200 K, 844 at
    /// 298.15 K and 1142 at 737 K (`docs/science/gas-heat-capacity.md`).
    pub fn dry_heat_capacity(&self, temperature: Kelvin) -> f64 {
        let dry = Self { h2o: 0.0, ..*self };
        dry.dry_molar_heat_capacity(temperature.0, AR_HEAT_CAPACITY) / dry.molar_mass()
    }

    /// Molar heat capacity of the dry air at `temperature_k`, J/(mol·K),
    /// with `argon` as argon's: the mean of the gases' capacities at that
    /// temperature ([`heat_capacity::molar_heat_capacity`]) weighted by
    /// their partial pressures (their mole fractions), the vapour left
    /// out; nitrogen's at that temperature when no dry gas is left. A
    /// negative or NaN part counts as none. The column's dry air reads it
    /// with its own argon (`column::DryAir::cp`), so that a test may
    /// change argon's.
    pub(crate) fn dry_molar_heat_capacity(&self, temperature_k: f64, argon: f64) -> f64 {
        let part = |p: f64| if p > 0.0 { p } else { 0.0 };
        let gases = [
            (part(self.n2), HeatGas::N2),
            (part(self.co2), HeatGas::Co2),
            (part(self.ch4), HeatGas::Ch4),
            (part(self.nh3), HeatGas::Nh3),
            (part(self.so2), HeatGas::So2),
            (part(self.o2), HeatGas::O2),
        ];
        let ar = part(self.ar);
        let pressure = gases.iter().map(|(p, _)| p).sum::<f64>() + ar;
        if pressure <= 0.0 {
            return molar_heat_capacity(HeatGas::N2, temperature_k);
        }
        let held: f64 = gases
            .iter()
            .filter(|(p, _)| *p > 0.0)
            .map(|&(p, gas)| p * molar_heat_capacity(gas, temperature_k))
            .sum();
        (held + ar * argon) / pressure
    }
}

/// The weights of the gases of an air on a body's surface, bar: each
/// gas's mass times the surface gravity over the surface's area,
/// `w_i = m_i g / (4 π R²)` ([`crate::outgassing::column_pressure`]), how
/// the system keeps an air, its chain and its climate alike
/// (`docs/science/planet-atmospheres.md`, "Weights and partial
/// pressures"). Weights add as masses do, and the dry air's surface
/// pressure is the sum of its gases' weights; but a gas's weight is its
/// partial pressure only when its molar mass is the air's mean, and a
/// partial pressure moves when any other gas comes or goes, where a
/// weight does not. A law that reads a partial pressure reads
/// [`Weights::partial_pressures`] of the air as it is when it reads it.
///
/// The water is kept apart. `h2o` is the vapour's weight, which the
/// column takes as its pressure at the surface, added to the dry air's
/// (`column::outgoing_longwave`: `p = Σ w_dry + e`), so that the surface
/// pressure is still the sum of the weights; it passes through
/// [`Weights::partial_pressures`] unchanged. A wet climate sets it to the
/// saturation pressure at its surface (`surface_vapour`), the vapour
/// weighing what it presses; a runaway's steam is the weight of the water
/// in its air. That is the column's convention, exact for a pure steam
/// air: in a mixed air the vapour's share of the moles would make its
/// partial pressure `M̄ / M_H2O` of its weight (a departure, issue #749,
/// `docs/science/planet-atmospheres.md`, "Weights and partial
/// pressures").
///
/// A negative or NaN part counts as none, as in [`PartialPressures`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weights {
    /// Nitrogen, bar.
    pub n2: f64,
    /// Carbon dioxide, bar.
    pub co2: f64,
    /// Water vapour, bar: its weight, taken as its pressure at the
    /// surface (see [`Weights`]).
    pub h2o: f64,
    /// Methane, bar.
    pub ch4: f64,
    /// Ammonia, bar.
    pub nh3: f64,
    /// Sulphur dioxide, bar.
    pub so2: f64,
    /// Oxygen, bar.
    pub o2: f64,
    /// Argon, bar.
    pub ar: f64,
}

impl Weights {
    /// The dry gases, each clamped at zero (a NaN part counts as none),
    /// with its molar mass, in the order N₂, CO₂, CH₄, NH₃, SO₂, O₂, Ar.
    fn dry(&self) -> [(f64, f64); 7] {
        let part = |w: f64| if w > 0.0 { w } else { 0.0 };
        [
            (part(self.n2), N2_MOLAR_MASS),
            (part(self.co2), CO2_MOLAR_MASS),
            (part(self.ch4), CH4_MOLAR_MASS),
            (part(self.nh3), NH3_MOLAR_MASS),
            (part(self.so2), SO2_MOLAR_MASS),
            (part(self.o2), O2_MOLAR_MASS),
            (part(self.ar), AR_MOLAR_MASS),
        ]
    }

    /// Surface pressure, bar: the sum of the weights and the vapour, each
    /// clamped at zero; the [`PartialPressures::total`] of
    /// [`Weights::partial_pressures`].
    pub fn total(&self) -> f64 {
        let vapour = if self.h2o > 0.0 { self.h2o } else { 0.0 };
        self.dry().iter().map(|(w, _)| w).sum::<f64>() + vapour
    }

    /// The partial pressures of the air whose gases weigh `self`: each
    /// dry gas's share of the dry air's moles times the dry air's
    /// pressure, the sum of the dry weights,
    ///
    /// ```text
    /// p_i = x_i Σ_j w_j,   x_i = (w_i / M_i) / Σ_j (w_j / M_j),
    /// ```
    ///
    /// the sums over the dry gases (all but water), `M_i` their molar
    /// masses ([`N2_MOLAR_MASS`] and the others). A definition: the moles
    /// of a gas are its mass over its molar mass, and a column's weight
    /// is its pressure. It keeps the dry air's pressure, and a gas of the
    /// air's mean molar mass keeps its weight. The vapour `h2o` passes
    /// through. No dry air gives none of each.
    pub fn partial_pressures(&self) -> PartialPressures {
        let dry = self.dry();
        let pressure: f64 = dry.iter().map(|(w, _)| w).sum();
        let moles: f64 = dry.iter().map(|(w, m)| w / m).sum();
        let p = |(w, m): (f64, f64)| {
            if moles > 0.0 {
                w / m / moles * pressure
            } else {
                0.0
            }
        };
        PartialPressures {
            n2: p(dry[0]),
            co2: p(dry[1]),
            h2o: self.h2o,
            ch4: p(dry[2]),
            nh3: p(dry[3]),
            so2: p(dry[4]),
            o2: p(dry[5]),
            ar: p(dry[6]),
        }
    }

    /// The weight, bar, at which a dry gas of molar mass `molar_mass`
    /// (kg/mol) holds the partial pressure `cap` in an air of the other
    /// dry gases `others` (whose own entry for that gas, and whose
    /// vapour, are not read: pass them as none), their weights held: the
    /// positive root of
    ///
    /// ```text
    /// w² + (B − cap) w − cap A M = 0,   A = Σ_j w_j / M_j,   B = Σ_j w_j,
    /// ```
    ///
    /// the sums over the other dry gases. A definition: with `w` of the
    /// gas, its partial pressure is `(w/M) / (A + w/M) · (B + w)`
    /// ([`Weights::partial_pressures`]), which rises with `w`; setting it
    /// to `cap` gives the quadratic (`docs/science/planet-atmospheres.md`,
    /// "Weights and partial pressures"). The root is taken in the form
    /// that does not cancel when `B` exceeds `cap`. It is how much of a
    /// condensing gas an air keeps when the gas's partial pressure may
    /// not pass its saturation `cap`: a weight over it condenses. A pure
    /// gas keeps `cap`. No pressure (`cap` zero, negative or NaN) keeps
    /// none; an infinite `cap` (past the critical point) keeps any.
    pub fn weight_at(others: &Weights, molar_mass: f64, cap: Bar) -> Bar {
        let cap = cap.0;
        if cap.is_nan() || cap <= 0.0 {
            return Bar(0.0);
        }
        if cap.is_infinite() {
            return Bar(f64::INFINITY);
        }
        let dry = others.dry();
        let a: f64 = dry.iter().map(|(w, m)| w / m).sum();
        let b: f64 = dry.iter().map(|(w, _)| w).sum();
        let c = cap * a * molar_mass;
        let d = b - cap;
        let root = (d * d + 4.0 * c).sqrt();
        Bar(if d > 0.0 {
            2.0 * c / (d + root)
        } else {
            (root - d) / 2.0
        })
    }

    /// The weights of an air given gas by gas as its code (`n2`, `co2`,
    /// `h2o`, `ch4`, `nh3`, `so2`, `o2`, `ar`, the contract's gas codes)
    /// and its weight, bar; a gas not given is none, a gas given twice
    /// keeps its last weight. The one conversion from an engine's air to
    /// [`Weights`] (#1193): a gas this struct has no field for is refused,
    /// never dropped, so that a new gas cannot vanish from the laws.
    ///
    /// # Errors
    ///
    /// [`UnknownGas`] for a code without a field.
    pub fn from_codes<'a>(
        gases: impl IntoIterator<Item = (&'a str, f64)>,
    ) -> Result<Weights, UnknownGas> {
        let mut air = Weights::default();
        for (code, weight) in gases {
            let field = match code {
                "n2" => &mut air.n2,
                "co2" => &mut air.co2,
                "h2o" => &mut air.h2o,
                "ch4" => &mut air.ch4,
                "nh3" => &mut air.nh3,
                "so2" => &mut air.so2,
                "o2" => &mut air.o2,
                "ar" => &mut air.ar,
                other => return Err(UnknownGas(other.to_string())),
            };
            *field = weight;
        }
        Ok(air)
    }
}

/// A gas code [`Weights::from_codes`] has no field for. Its `Display` is
/// a code with its parameter: `science.gases.unknown-gas: gas=xe`.
#[derive(Clone, Debug, PartialEq)]
pub struct UnknownGas(pub String);

impl std::fmt::Display for UnknownGas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "science.gases.unknown-gas: gas={}", self.0)
    }
}

impl std::error::Error for UnknownGas {}

/// Source: molar mass of N2, 2 x 14.007 g/mol, in kg/mol (IUPAC 2021
/// standard atomic weights, abridged: Prohaska et al. 2022, Pure Appl.
/// Chem. 94, 573, doi:10.1515/pac-2019-0603; legacy `spectrum.rs`).
pub const N2_MOLAR_MASS: f64 = 28.014e-3;
/// Source: molar mass of CO2, 12.011 + 2 x 15.999 g/mol, in kg/mol (IUPAC
/// 2021 standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const CO2_MOLAR_MASS: f64 = 44.009e-3;
/// Source: molar mass of H2O, 2 x 1.008 + 15.999 g/mol, in kg/mol (IUPAC
/// 2021 standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const H2O_MOLAR_MASS: f64 = 18.015e-3;
/// Source: molar mass of CH4, 12.011 + 4 x 1.008 g/mol, in kg/mol (IUPAC
/// 2021 standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const CH4_MOLAR_MASS: f64 = 16.043e-3;
/// Source: molar mass of NH3, 14.007 + 3 x 1.008 g/mol, in kg/mol (IUPAC
/// 2021 standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const NH3_MOLAR_MASS: f64 = 17.031e-3;
/// Source: molar mass of SO2, 32.06 + 2 x 15.999 g/mol, in kg/mol (IUPAC
/// 2021 standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const SO2_MOLAR_MASS: f64 = 64.058e-3;
/// Source: molar mass of O2, 2 x 15.999 g/mol, in kg/mol (IUPAC 2021
/// standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const O2_MOLAR_MASS: f64 = 31.998e-3;
/// Source: molar mass of O3, 3 x 15.999 g/mol, in kg/mol (IUPAC 2021
/// standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const O3_MOLAR_MASS: f64 = 47.997e-3;
/// Source: molar mass of N2O, 2 x 14.007 + 15.999 g/mol, in kg/mol (IUPAC
/// 2021 standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const N2O_MOLAR_MASS: f64 = 44.013e-3;
/// Source: molar mass of C2H6, 2 x 12.011 + 6 x 1.008 g/mol, in kg/mol
/// (IUPAC 2021 standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const C2H6_MOLAR_MASS: f64 = 30.070e-3;
/// Source: molar mass of C2H2, 2 x 12.011 + 2 x 1.008 g/mol, in kg/mol
/// (IUPAC 2021 standard atomic weights, abridged, doi:10.1515/pac-2019-0603).
pub const C2H2_MOLAR_MASS: f64 = 26.038e-3;
/// Source: molar mass of Ar, 39.95 g/mol, in kg/mol (CIAAW abridged
/// standard atomic weights 2024, after the IUPAC Atomic Weights 2021,
/// ciaaw.org/abridged-atomic-weights.htm, read 2026-11-23). The air's
/// argon is 99.6 % argon-40 (39.962 g/mol): the 0.03 % between them is
/// left out.
pub const AR_MOLAR_MASS: f64 = 39.95e-3;

/// Source: molar heat capacity of Ar gas, 20.786 J/(mol K) on every row
/// of its table from 100 to 6000 K (Chase 1998, *NIST-JANAF Thermochemical
/// Tables*, 4th ed., J. Phys. Chem. Ref. Data Monograph 9, table Ar-001,
/// <https://janaf.nist.gov/tables/Ar-001.txt>, read 2026-11-30): 5/2 R, a
/// monatomic gas, which stores no heat in rotation or vibration. The other
/// gases' move with temperature ([`heat_capacity::molar_heat_capacity`]).
pub const AR_HEAT_CAPACITY: f64 = 20.786;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::radiation::test_points::EARTH_DRY_AIR_BY_VOLUME;

    #[test]
    fn partial_pressures_ignore_negative_parts() {
        let gases = PartialPressures {
            co2: 1.0,
            h2o: -1e-12,
            ch4: f64::NAN,
            ..PartialPressures::default()
        };
        assert_eq!(gases.total(), 1.0);
    }

    /// Source: study 37's reference Earth's dry air by weight, bar: 0.746
    /// of N₂, 0.228 of O₂ and 0.01294 of argon, with the `Modern` methane
    /// law's 3.6782e-7 bar around the Sun (`life_gases::modern_methane`),
    /// which study 37 reads as 672.8 ppb by moles
    /// (`docs/science/life-gases.md`, "In the app").
    const STUDY_37_AIR: Weights = Weights {
        n2: 0.746,
        co2: 0.0,
        h2o: 0.0,
        ch4: 3.6782e-7,
        nh3: 0.0,
        so2: 0.0,
        o2: 0.228,
        ar: 0.012_94,
    };

    /// Source: study 37's methane in [`STUDY_37_AIR`], 672.8 ppb by
    /// moles, to its 0.1 ppb.
    const STUDY_37_PPB: (f64, f64) = (672.8, 0.05);

    #[test]
    fn weights_read_as_study_37_reads_its_methane() {
        let air = STUDY_37_AIR.partial_pressures();
        let ppb = air.ch4 / air.total() * 1e9;
        let (expected, within) = STUDY_37_PPB;
        assert!((ppb - expected).abs() <= within, "{ppb} ppb");
    }

    #[test]
    fn weights_keep_the_pressure_and_a_pure_gas() {
        // Definition: the dry air's pressure is the sum of its weights,
        // a lone gas is its own partial pressure, and the vapour passes
        // through.
        let air = Weights {
            h2o: 0.02,
            ..STUDY_37_AIR
        };
        let p = air.partial_pressures();
        let dry = 0.746 + 0.228 + 0.012_94 + 3.6782e-7;
        assert!((p.total() - p.h2o - dry).abs() < 1e-12, "{p:?}");
        assert_eq!(p.h2o, 0.02);
        // A gas lighter than the mean gains, a heavier one loses.
        assert!(p.ch4 > STUDY_37_AIR.ch4 && p.n2 > STUDY_37_AIR.n2);
        assert!(p.o2 < STUDY_37_AIR.o2 && p.ar < STUDY_37_AIR.ar);
        let pure = Weights {
            co2: 92.0,
            ..Weights::default()
        };
        assert_eq!(pure.partial_pressures().co2, 92.0);
    }

    /// Source: Earth's dry air by volume, 78.08 % N₂, 20.95 % O₂ and
    /// 9340 ppm of argon (NASA Earth fact sheet), whose mass is 0.7551 N₂
    /// and 1.288 % argon (`docs/science/planet-atmospheres.md`, "Earth's
    /// N₂ target" and "Earth's argon, measured", at the fact sheet's
    /// 28.97 g/mol), to their last digit.
    const EARTH_BY_VOLUME: PartialPressures = PartialPressures {
        co2: 0.0,
        ..EARTH_DRY_AIR_BY_VOLUME
    };
    /// Source: see [`EARTH_BY_VOLUME`]: the mass shares of N₂ and argon.
    const EARTH_BY_MASS: [f64; 2] = [0.7551, 0.012_88];

    /// Definition: the tolerance on [`EARTH_BY_MASS`], 1e-3 of the share:
    /// the three gases' mean molar mass is 28.960 g/mol, where the fact
    /// sheet's 28.97 counts the 0.04 % of the air left out (CO₂, neon).
    const MEAN_MOLAR_MASS_GAP: f64 = 1e-3;

    #[test]
    fn a_measured_air_weighs_its_mass_shares() {
        let w = EARTH_BY_VOLUME.weights();
        let total = w.total();
        assert!((total - EARTH_BY_VOLUME.total()).abs() < 1e-15, "{w:?}");
        for (share, expected) in [w.n2 / total, w.ar / total].into_iter().zip(EARTH_BY_MASS) {
            assert!(
                (share / expected - 1.0).abs() <= MEAN_MOLAR_MASS_GAP,
                "{share} against {expected}"
            );
        }
        // And back: the inverse of `partial_pressures`.
        let back = w.partial_pressures();
        for (a, b) in [
            (back.n2, EARTH_BY_VOLUME.n2),
            (back.o2, EARTH_BY_VOLUME.o2),
            (back.ar, EARTH_BY_VOLUME.ar),
        ] {
            assert!((a / b - 1.0).abs() < 1e-12, "{back:?}");
        }
    }

    /// Definition: the closed form's check worked by hand in
    /// `docs/science/planet-atmospheres.md` ("Weights and partial
    /// pressures"): over a Titan's 1.422 bar of N₂ by weight, a methane
    /// capped at 0.08 bar keeps 0.0469 bar by weight (the quadratic
    /// `w² + 1.342 w − 0.06515 = 0`), where scaling its weight by its
    /// partial pressure's share would leave it 40 % over the cap.
    const TITAN_CHECK: (f64, f64, f64) = (1.422, 0.08, 0.0469);

    #[test]
    fn the_weight_at_a_cap_reads_back_the_cap() {
        let (n2, cap, kept) = TITAN_CHECK;
        let others = Weights {
            n2,
            ..Weights::default()
        };
        let w = Weights::weight_at(&others, CH4_MOLAR_MASS, Bar(cap)).0;
        assert!((w - kept).abs() < 5e-5, "{w}");
        let read = Weights { ch4: w, ..others }.partial_pressures().ch4;
        assert!((read / cap - 1.0).abs() < 1e-12, "{read}");
        // A cap over the others' weight (the other branch of the root),
        // a pure gas, and the ends.
        let thin = Weights {
            n2: 1e-3,
            ar: 1e-4,
            ..Weights::default()
        };
        let w = Weights::weight_at(&thin, CO2_MOLAR_MASS, Bar(0.5)).0;
        let read = Weights { co2: w, ..thin }.partial_pressures().co2;
        assert!((read / 0.5 - 1.0).abs() < 1e-12, "{read}");
        let pure = Weights::weight_at(&Weights::default(), N2_MOLAR_MASS, Bar(1.4e-5)).0;
        assert_eq!(pure, 1.4e-5);
        assert_eq!(Weights::weight_at(&others, CH4_MOLAR_MASS, Bar(0.0)).0, 0.0);
        assert_eq!(
            Weights::weight_at(&others, CH4_MOLAR_MASS, Bar(f64::NAN)).0,
            0.0
        );
        assert!(
            Weights::weight_at(&others, CH4_MOLAR_MASS, Bar(f64::INFINITY))
                .0
                .is_infinite()
        );
    }

    #[test]
    fn weights_ignore_negative_parts_and_no_air_is_none() {
        let air = Weights {
            n2: 1.0,
            ch4: f64::NAN,
            ar: -1e-12,
            ..Weights::default()
        };
        let p = air.partial_pressures();
        assert_eq!((p.n2, p.ch4, p.ar), (1.0, 0.0, 0.0));
        assert_eq!(
            Weights::default().partial_pressures(),
            PartialPressures::default()
        );
    }

    #[test]
    fn weights_from_codes_fill_every_field_and_refuse_an_unknown_gas() {
        let codes = ["n2", "co2", "h2o", "ch4", "nh3", "so2", "o2", "ar"];
        let air = Weights::from_codes(codes.iter().zip(1..).map(|(c, i)| (*c, f64::from(i))));
        let expected = Weights {
            n2: 1.0,
            co2: 2.0,
            h2o: 3.0,
            ch4: 4.0,
            nh3: 5.0,
            so2: 6.0,
            o2: 7.0,
            ar: 8.0,
        };
        assert_eq!(air, Ok(expected));
        assert_eq!(Weights::from_codes([]), Ok(Weights::default()));
        assert_eq!(
            Weights::from_codes([("n2", 1.0), ("xe", 1.0)]),
            Err(UnknownGas("xe".into()))
        );
    }
}
