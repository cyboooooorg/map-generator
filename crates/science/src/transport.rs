//! Transport properties of a dilute gas: the viscosity of a gas and of an
//! air, and the diffusivity of water vapour in an air.
//!
//! Reference: `docs/science/surface-layers.md`, "Snow that turns to
//! vapour" (study
//! [50 § 2.5](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers#25-sublimation-of-the-pack-issue-979)).
//!
//! The viscosity of each gas is Chapman-Enskog's with a Lennard-Jones
//! potential (Svehla 1962, Eq. 1; Svehla's σ and ε/k, his Table I(a)),
//! with the collision integral of Neufeld, Janzen & Aziz as Poling,
//! Prausnitz & O'Connell (2001, Eq. 9-4.3) print it; an air's is Wilke's
//! (1950) mixture (Poling Eqs. 9-5.13 to 9-5.15). The diffusivity of vapour in
//! N₂ and CO₂ is Burgess's (2024) fit to Hellmann's first-principles
//! values; O₂ and Ar take N₂'s; CH₄, NH₃ and SO₂ scale a reference by the
//! ratio of Fuller et al.'s (1966) correlation (Poling Eq. 11-4.4), and
//! an air's is Blanc's (1908) law (Poling Eq. 11-7.4). Both are for a
//! dilute gas: the diffusivity goes as 1/p, the viscosity not at all.
//!
//! An air's properties are those of its dry part (the partial pressures
//! without the vapour, renormalised): the vapour is what diffuses, not a
//! part of the medium. An air with no dry gas has none.

use crate::constants::{AVOGADRO, PASCALS_PER_BAR, STANDARD_ATMOSPHERE};
use crate::radiation::gases::{
    AR_MOLAR_MASS, CH4_MOLAR_MASS, CO2_MOLAR_MASS, H2O_MOLAR_MASS, N2_MOLAR_MASS, NH3_MOLAR_MASS,
    O2_MOLAR_MASS, PartialPressures, SO2_MOLAR_MASS, Weights,
};
use crate::units::{Kelvin, MetrePerSecondSquared, Pascal};

/// A gas of an air, with its transport parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gas {
    /// Nitrogen.
    N2,
    /// Carbon dioxide.
    Co2,
    /// Methane.
    Ch4,
    /// Ammonia.
    Nh3,
    /// Sulphur dioxide.
    So2,
    /// Oxygen.
    O2,
    /// Argon.
    Ar,
    /// Water vapour.
    H2o,
}

/// Definition: the dry gases in the order of `PartialPressures::dry`.
const DRY: [Gas; 7] = [
    Gas::N2,
    Gas::Co2,
    Gas::Ch4,
    Gas::Nh3,
    Gas::So2,
    Gas::O2,
    Gas::Ar,
];

/// The Lennard-Jones parameters of a gas: σ, Å, and ε/k, K.
#[derive(Clone, Copy, Debug, PartialEq)]
struct LennardJones {
    sigma: f64,
    epsilon: f64,
}

/// Source: Svehla (1962), NASA TR R-132, Table I(a), N₂: σ = 3.798 Å,
/// ε/k = 71.4 K (fitted on viscosity data).
const N2_LJ: LennardJones = LennardJones {
    sigma: 3.798,
    epsilon: 71.4,
};
/// Source: Svehla (1962), Table I(a), CO₂: σ = 3.941 Å, ε/k = 195.2 K.
const CO2_LJ: LennardJones = LennardJones {
    sigma: 3.941,
    epsilon: 195.2,
};
/// Source: Svehla (1962), Table I(a), CH₄: σ = 3.758 Å, ε/k = 148.6 K.
const CH4_LJ: LennardJones = LennardJones {
    sigma: 3.758,
    epsilon: 148.6,
};
/// Source: Svehla (1962), Table I(a), NH₃: σ = 2.900 Å, ε/k = 558.3 K.
const NH3_LJ: LennardJones = LennardJones {
    sigma: 2.900,
    epsilon: 558.3,
};
/// Source: Svehla (1962), Table I(a), SO₂: σ = 4.112 Å, ε/k = 335.4 K.
const SO2_LJ: LennardJones = LennardJones {
    sigma: 4.112,
    epsilon: 335.4,
};
/// Source: Svehla (1962), Table I(a), O₂: σ = 3.467 Å, ε/k = 106.7 K.
const O2_LJ: LennardJones = LennardJones {
    sigma: 3.467,
    epsilon: 106.7,
};
/// Source: Svehla (1962), Table I(a), Ar: σ = 3.542 Å, ε/k = 93.3 K.
const AR_LJ: LennardJones = LennardJones {
    sigma: 3.542,
    epsilon: 93.3,
};
/// Source: Svehla (1962), Table I(a), H₂O: σ = 2.641 Å, ε/k = 809.1 K.
const H2O_LJ: LennardJones = LennardJones {
    sigma: 2.641,
    epsilon: 809.1,
};

/// Source: Svehla (1962), Eq. 1, the Chapman-Enskog viscosity of a dilute
/// gas, `η × 10⁶ = 26.693 √(M T) / (σ² Ω)`, η in poise, M in g/mol, T in
/// K, σ in Å (Poling et al. 2001 print 26.69, Eq. 9-3.9).
const CHAPMAN_ENSKOG: f64 = 26.693;

/// Source: Poling, Prausnitz & O'Connell (2001), Eq. 9-4.3, Neufeld,
/// Janzen & Aziz's (1972) viscosity collision integral `Ω = A T*^−B +
/// C e^(−D T*) + E e^(−F T*)`, A to F, for 0.3 ≤ T* ≤ 100 (average
/// deviation 0.064 % from the tabulated values); read in Poling, the
/// 1972 paper not read.
const NEUFELD: [f64; 6] = [1.16145, 0.14874, 0.52487, 0.77320, 2.16178, 2.43787];

/// Definition: a micropoise is 1e-7 Pa s (1 P = 0.1 Pa s).
const MICROPOISE: f64 = 1e-7;

/// Definition: grams per kilogram.
const GRAMS_PER_KILOGRAM: f64 = 1e3;

/// Source: Burgess (2024), NIST TN 2279, Table 1a, H₂O in N₂, from
/// Hellmann (2019): `ln(D / cm² s⁻¹) = A + B/T + C ln T` at 101.325 kPa,
/// A, B, C; 150-2000 K, expanded uncertainty 2-3 %.
const H2O_IN_N2: [f64; 3] = [-10.324, -84.181, 1.620];

/// Source: Burgess (2024), NIST TN 2279, Table 1a, H₂O in CO₂, from
/// Hellmann (2019): A, B, C as [`H2O_IN_N2`]; 250-2000 K, 2-3 %.
const H2O_IN_CO2: [f64; 3] = [-10.298, -180.060, 1.597];

/// Definition: square metres per square centimetre.
const SQUARE_CENTIMETRE: f64 = 1e-4;

/// Source: Fuller, Schettler & Giddings (1966), the diffusion volume of
/// H₂O, 13.1 (Poling et al. 2001, Table 11-1, simple molecules).
const H2O_VOLUME: f64 = 13.1;
/// Source: Fuller et al. (1966), N₂, 18.5 (Poling Table 11-1).
const N2_VOLUME: f64 = 18.5;
/// Source: Fuller et al. (1966), CO₂, 26.9 (Poling Table 11-1).
const CO2_VOLUME: f64 = 26.9;
/// Source: Fuller et al. (1966), NH₃, 20.7 (Poling Table 11-1).
const NH3_VOLUME: f64 = 20.7;
/// Source: Fuller et al. (1966), SO₂, 41.8 (Poling Table 11-1).
const SO2_VOLUME: f64 = 41.8;
/// Source: Fuller et al. (1966), O₂, 16.3 (Poling Table 11-1).
const O2_VOLUME: f64 = 16.3;
/// Source: Fuller et al. (1966), Ar, 16.2 (Poling Table 11-1).
const AR_VOLUME: f64 = 16.2;
/// Source: Fuller et al. (1966), the atomic increments of C, 15.9, and
/// H, 2.31 (Poling Table 11-1): CH₄ is 15.9 + 4 × 2.31.
const CH4_VOLUME: f64 = 15.9 + 4.0 * 2.31;

impl Gas {
    /// Molar mass, kg/mol (`crate::radiation::gases`).
    pub fn molar_mass(self) -> f64 {
        match self {
            Gas::N2 => N2_MOLAR_MASS,
            Gas::Co2 => CO2_MOLAR_MASS,
            Gas::Ch4 => CH4_MOLAR_MASS,
            Gas::Nh3 => NH3_MOLAR_MASS,
            Gas::So2 => SO2_MOLAR_MASS,
            Gas::O2 => O2_MOLAR_MASS,
            Gas::Ar => AR_MOLAR_MASS,
            Gas::H2o => H2O_MOLAR_MASS,
        }
    }

    fn lennard_jones(self) -> LennardJones {
        match self {
            Gas::N2 => N2_LJ,
            Gas::Co2 => CO2_LJ,
            Gas::Ch4 => CH4_LJ,
            Gas::Nh3 => NH3_LJ,
            Gas::So2 => SO2_LJ,
            Gas::O2 => O2_LJ,
            Gas::Ar => AR_LJ,
            Gas::H2o => H2O_LJ,
        }
    }

    fn diffusion_volume(self) -> f64 {
        match self {
            Gas::N2 => N2_VOLUME,
            Gas::Co2 => CO2_VOLUME,
            Gas::Ch4 => CH4_VOLUME,
            Gas::Nh3 => NH3_VOLUME,
            Gas::So2 => SO2_VOLUME,
            Gas::O2 => O2_VOLUME,
            Gas::Ar => AR_VOLUME,
            Gas::H2o => H2O_VOLUME,
        }
    }
}

/// Neufeld et al.'s collision integral at the reduced temperature `ts`
/// (Poling Eq. 9-4.3); used outside its 0.3-100 range as it is.
fn collision_integral(ts: f64) -> f64 {
    let [a, b, c, d, e, f] = NEUFELD;
    a * ts.powf(-b) + c * (-d * ts).exp() + e * (-f * ts).exp()
}

/// The viscosity of `gas` at `t` in the dilute limit, Pa s:
/// `26.693 √(M T) / (σ² Ω(T k/ε))` micropoise (Svehla 1962, Eq. 1).
/// N₂ at 300 K: about 17.7 µPa s (Lemmon & Jacobsen 2004: 17.88).
pub fn viscosity(gas: Gas, t: Kelvin) -> f64 {
    let lj = gas.lennard_jones();
    let m = gas.molar_mass() * GRAMS_PER_KILOGRAM;
    CHAPMAN_ENSKOG * (m * t.0).sqrt() / (lj.sigma * lj.sigma * collision_integral(t.0 / lj.epsilon))
        * MICROPOISE
}

/// The mole fractions of the dry gases of `air`, in the order of [`DRY`];
/// `None` when the dry partial pressures are all 0.
fn dry_fractions(air: &PartialPressures) -> Option<[f64; 7]> {
    let dry = air.dry();
    let total: f64 = dry.iter().map(|(p, _)| p).sum();
    (total > 0.0).then(|| dry.map(|(p, _)| p / total))
}

/// The viscosity of the dry part of `air` at `t`, Pa s: Wilke's (1950)
/// mixture of its gases' [`viscosity`],
/// `η = Σ_i x_i η_i / Σ_j x_j φ_ij`,
/// `φ_ij = [1 + (η_i/η_j)^½ (M_j/M_i)^¼]² / [8 (1 + M_i/M_j)]^½`
/// (Poling et al. 2001, Eqs. 9-5.13, 9-5.14). Earth's air at 300 K:
/// about 18.4 µPa s (Lemmon & Jacobsen 2004: 18.52). `None` when the dry
/// partial pressures are all 0.
pub fn air_viscosity(air: &PartialPressures, t: Kelvin) -> Option<f64> {
    let x = dry_fractions(air)?;
    let eta = DRY.map(|gas| viscosity(gas, t));
    let m = DRY.map(Gas::molar_mass);
    let held = |i: &usize| x[*i] > 0.0;
    Some(
        (0..DRY.len())
            .filter(held)
            .map(|i| {
                let denominator: f64 = (0..DRY.len())
                    .filter(held)
                    .map(|j| {
                        let top = 1.0 + (eta[i] / eta[j]).sqrt() * (m[j] / m[i]).powf(0.25);
                        // Source: Wilke (1950) mixture viscosity, Φ = (1 + √(η_i/η_j) (M_j/M_i)^¼)² / √(8 (1 + M_i/M_j)).
                        x[j] * top * top / (8.0 * (1.0 + m[i] / m[j])).sqrt()
                    })
                    .sum();
                x[i] * eta[i] / denominator
            })
            .sum(),
    )
}

/// Burgess's (2024) fit `exp(A + B/T + C ln T)`, cm² s⁻¹ at 101.325 kPa.
fn burgess(fit: [f64; 3], t: f64) -> f64 {
    let [a, b, c] = fit;
    (a + b / t + c * t.ln()).exp()
}

/// The ratio of Fuller et al.'s (1966) diffusivity of vapour in `gas` to
/// that in `reference` (Poling Eq. 11-4.4):
/// `D ∝ 1 / (M_AB^½ (V_w^⅓ + V^⅓)²)`, `M_AB = 2 / (1/M_w + 1/M)`; the
/// temperature and the pressure cancel.
fn fuller_ratio(gas: Gas, reference: Gas) -> f64 {
    let term = |g: Gas| {
        let pair = 2.0 / (1.0 / H2O_MOLAR_MASS + 1.0 / g.molar_mass());
        let volumes = H2O_VOLUME.cbrt() + g.diffusion_volume().cbrt();
        pair.sqrt() * volumes * volumes
    };
    term(reference) / term(gas)
}

/// The diffusivity of water vapour in pure `gas` at `t` and `p`, m² s⁻¹:
/// Burgess's (2024) fit for N₂ (also O₂ and Ar) and CO₂; CH₄ and NH₃ as
/// N₂'s, SO₂ as CO₂'s, times [`fuller_ratio`]; scaled from 101.325 kPa
/// as 1/p. Only the dry gases ([`DRY`]) are asked: vapour in vapour has
/// no value here.
fn binary_diffusivity(gas: Gas, t: Kelvin, p: Pascal) -> f64 {
    let at_one_atmosphere = match gas {
        Gas::N2 | Gas::O2 | Gas::Ar => burgess(H2O_IN_N2, t.0),
        Gas::Co2 => burgess(H2O_IN_CO2, t.0),
        Gas::So2 => burgess(H2O_IN_CO2, t.0) * fuller_ratio(gas, Gas::Co2),
        Gas::Ch4 | Gas::Nh3 => burgess(H2O_IN_N2, t.0) * fuller_ratio(gas, Gas::N2),
        Gas::H2o => unreachable!("a dry air holds no vapour: only `DRY` gases reach here"),
    };
    at_one_atmosphere * SQUARE_CENTIMETRE * STANDARD_ATMOSPHERE.0 / p.0
}

/// The diffusivity of water vapour in the dry part of `air` at `t` and
/// `p`, m² s⁻¹: Blanc's law over its gases, `1/D = Σ_j x_j / D_j`
/// (Poling et al. 2001, Eq. 11-7.4). In Earth's air at 298 K and 1 atm
/// about 0.25 cm² s⁻¹ (Burgess 2024: 0.254 in N₂). `None` when the dry
/// partial pressures are all 0.
pub fn vapour_diffusivity(air: &PartialPressures, t: Kelvin, p: Pascal) -> Option<f64> {
    let x = dry_fractions(air)?;
    let inverse: f64 = DRY
        .iter()
        .zip(x)
        .filter(|(_, x)| *x > 0.0)
        .map(|(&gas, x)| x / binary_diffusivity(gas, t, p))
        .sum();
    Some(1.0 / inverse)
}

/// Definition: square metres in a square angstrom.
const SQUARE_ANGSTROM: f64 = 1e-20;

/// Whether the ground under `air` (its gases' weights) at `gravity` lies
/// above the exobase: a molecule leaving it upward meets less than one
/// other on average, `Σ N_i Q_i < 1`, with `N_i = w_i N_A / (M_i g)` the
/// molecules of each gas over a unit of ground and `Q = π σ²` the
/// collision cross-section of its Svehla (1962) diameter. The exobase is
/// where the mean free path equals the scale height, so where the column
/// above holds `1 / Q` molecules (Gronoff et al. 2020, §§ 2.1.1.1 and 3.3.3). Such an
/// air is a surface-bounded exosphere, as the Moon's and Mercury's: it has
/// no convection and no profile (#1374). An air of no gas is one too.
///
/// Page: `docs/science/atmospheres.md`.
pub fn collisionless(air: &Weights, gravity: MetrePerSecondSquared) -> bool {
    let weights = [
        (Gas::N2, air.n2),
        (Gas::Co2, air.co2),
        (Gas::Ch4, air.ch4),
        (Gas::Nh3, air.nh3),
        (Gas::So2, air.so2),
        (Gas::O2, air.o2),
        (Gas::Ar, air.ar),
        (Gas::H2o, air.h2o),
    ];
    let met: f64 = weights
        .iter()
        .map(|&(gas, weight)| {
            let sigma = gas.lennard_jones().sigma;
            let molecules =
                weight.max(0.0) * PASCALS_PER_BAR * AVOGADRO / (gas.molar_mass() * gravity.0);
            molecules * std::f64::consts::PI * sigma * sigma * SQUARE_ANGSTROM
        })
        .sum();
    met < 1.0
}

#[cfg(test)]
#[path = "transport_tests.rs"]
mod tests;
