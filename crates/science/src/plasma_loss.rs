//! The air a giant's magnetosphere takes from its moons: its plasma and
//! the ions it picks up knock the molecules of their exobase out
//! (atmospheric sputtering). See `docs/science/planet-atmospheres.md`,
//! "Plasma loss of a giant's moon".

use crate::constants::{EARTH_MASS, EARTH_MASSES_PER_JUPITER_MASS, JOULES_PER_KEV};
use crate::units::{Bar, Gyr, Kilogram, Metre, MetrePerSecond, MetrePerSecondSquared, Pascal};

/// Source: the air the four Galilean moons would lose to Jupiter's plasma
/// in 4 Gyr, had they a thick one, 1e26 u/cm²: Johnson 2004 (ApJ 609, L99,
/// doi:10.1086/422912), Table 2, with the orbits in Jupiter radii. Io's is
/// twice its present loss, for a wider and looser air; the three others
/// are Io's scaled by the pressure of the plasma, "a very rough estimate"
/// (his section 4). Present plasma throughout: he expects a denser one
/// early on.
const JOVIAN_LOSS: [(f64, f64); 4] = [(5.9, 2000.0), (9.4, 150.0), (15.0, 20.0), (26.4, 2.0)];

/// Source: the time [`JOVIAN_LOSS`] runs over, 4 Gyr (Johnson 2004, Table 2).
const LOSS_TIME: Gyr = Gyr(4.0);

/// Source: Io's escape energy, 0.034 eV/u (Johnson 2004, Table 2), the one
/// [`JOVIAN_LOSS`] is scaled from. The loss goes as its inverse (his
/// section 3), whatever the gas.
const IO_ESCAPE_ENERGY_EV: f64 = 0.034;

/// Calibration: power of the giant's mass in the loss, at a given orbit in
/// its radii, 2.4 (the user's choice, 2026-12-31, #559), set on Titan alone:
/// 0.3e26 u/cm² in 4 Gyr at 20.3 Saturn radii (Johnson 2004, Table 2).
/// Searched and not found: a law for the plasma of another giant. Above
/// Jupiter's mass the loss stays Jupiter's (the user's choice, 2026-12-31,
/// #559): nothing measured holds the power there.
const HOST_MASS_EXPONENT: f64 = 2.4;

/// Source: the atomic mass constant, 1.660 539 068 92e-27 kg (CODATA 2022).
const ATOMIC_MASS: Kilogram = Kilogram(1.660_539_068_92e-27);

/// A giant as the plasma its moons cross reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlasmaHost {
    pub mass: Kilogram,
    pub radius: Metre,
}

/// The loss of [`JOVIAN_LOSS`] at `radii` from Jupiter, 1e26 u/cm² in
/// 4 Gyr: interpolated in log-log. Its last segment extended outwards is a calibration, nothing
/// being published there. Inside Io's orbit, Io's: a calibration (the user's choice, 2026-12-31,
/// #559), nothing being published there.
fn jovian_loss(radii: f64) -> f64 {
    let last = JOVIAN_LOSS.len() - 2;
    let i = (1..=last)
        .rev()
        .find(|&i| radii >= JOVIAN_LOSS[i].0)
        .unwrap_or(0);
    let ((near, high), (far, low)) = (JOVIAN_LOSS[i], JOVIAN_LOSS[i + 1]);
    let slope = (low / high).ln() / (far / near).ln();
    high * (radii.max(near) / near).powf(slope)
}

/// The weight of the air a moon of surface `gravity` and `escape_velocity`
/// loses over an `age` at `axis` from `host`, whatever air it has: the
/// mass per unit area of [`JOVIAN_LOSS`] at that many radii of the giant,
/// times `(M / M_J)^`[`HOST_MASS_EXPONENT`] (1 above Jupiter's mass), times Io's escape energy over
/// the moon's, in proportion to the age.
pub fn plasma_loss(
    gravity: MetrePerSecondSquared,
    escape_velocity: MetrePerSecond,
    host: PlasmaHost,
    axis: Metre,
    age: Gyr,
) -> Bar {
    let jupiters = host.mass.0 / (EARTH_MASS.0 * EARTH_MASSES_PER_JUPITER_MASS);
    let io = 2.0 * IO_ESCAPE_ENERGY_EV * JOULES_PER_KEV / 1e3 / ATOMIC_MASS.0;
    // Definition: 1e26 u/cm² in kg/m².
    let jovian = jovian_loss(axis.0 / host.radius.0) * 1e26 * 1e4 * ATOMIC_MASS.0;
    let column = jovian * jupiters.min(1.0).powf(HOST_MASS_EXPONENT) * io
        / escape_velocity.0.powi(2)
        * (age.0 / LOSS_TIME.0);
    Pascal(column * gravity.0).into()
}

#[cfg(test)]
#[path = "plasma_loss_tests.rs"]
mod tests;
