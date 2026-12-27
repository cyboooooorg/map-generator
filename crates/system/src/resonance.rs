//! The equilibrium heat of a moon in a 2:1 chain (#1371): the tide its
//! giant raises on the pair, with a `k2/Q` the resonance lock sets
//! ([`science::tides::locked_k2_over_q`]), or Jupiter's when the innermost
//! moon sets none (#1395), shared by the two moons.

use std::borrow::Cow;

use science::heat::ENVELOPED_K2_OVER_Q;
use science::orbit;
use science::tides::{self, Orbiter};
use science::units::{
    AstronomicalUnit, EarthMass, EarthRadius, Fraction, Gyr, Kilogram, Metre, Second, SolarMass,
    Watt, Year,
};
use timeline::{Code, NodeValue, NodeValueOf, Provenance, Trace, Traced};

use crate::SystemError;

mod codes {
    pub(crate) const HOST_K2_OVER_Q: &str = "system.moons.host-k2-over-q";
    pub(crate) const RESONANCE_HEAT: &str = "system.moons.resonance-heat";
}

/// Calibration: the migration time of the innermost moon of a chain, in
/// ages of the system, 1.0: Fuller, Luan & Quataert 2016
/// (arXiv:1601.05804, eq. 1 and 12, "comparable to the age of the solar
/// system"). Checked: Saturn on Enceladus 2.2e-4 against (2.3 +/- 0.7)e-4
/// (Lainey et al. 2012, arXiv:1204.0895 abstract), Jupiter on Io 8.5e-6
/// against 1.1e-5 (Lainey et al. 2009).
pub(crate) const MIGRATION_AGES: f64 = 1.0;

/// Calibration: the greatest `k2/Q` of a giant, 3e-3: Saturn's at Titan's
/// frequency from radio tracking, Im(k2) = (3.08 +/- 0.55)e-3 at 3 sigma,
/// Q 124 with k2 0.382 (Lainey et al. 2020, arXiv:2006.06854, table 1 and
/// text, submitted version). Their astrometry gives twice as much, far
/// less tightly (Q 61, +240/-31); Jacobson 2022 (AJ 164, 199), who could
/// not replicate the radio result, finds a Q about ten times larger, 1224
/// +/- 119, a k2/Q of (3.13 +/- 0.31)e-4. Petricca et al. 2025 lower Lainey
/// et al.'s Q to about 75 once Titan's own dissipation is counted (same
/// expansion rate, not an independent measurement); Magnanini et al. 2026
/// (abstract) confirm a low Q. Not a limit of structure: searched, none
/// found (Wiki studies 99 and 100).
pub(crate) const MAX_HOST_K2_OVER_Q: f64 = 3e-3;

/// A giant's `k2/Q`: a number with no unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct K2OverQ(pub f64);

impl NodeValueOf for K2OverQ {
    fn node_value(&self) -> NodeValue {
        NodeValue::Number {
            value: self.0,
            unit: Cow::Borrowed(Fraction::SYMBOL),
        }
    }
}

type Moon<'a> = (&'a Traced<EarthMass>, &'a Traced<AstronomicalUnit>);

fn orbiter(host: SolarMass, (mass, axis): Moon) -> Orbiter {
    Orbiter {
        mass: Kilogram::from(*mass.value()),
        semi_major_axis: Metre::from(*axis.value()),
        period: Second::from(orbit::period(*axis.value(), host)),
    }
}

/// The `k2/Q` of the giant `host` of `radius` that migrates its
/// `innermost` chain moon out in [`MIGRATION_AGES`] ages of `age`, at most
/// [`MAX_HOST_K2_OVER_Q`]. When `pushed`, the innermost moon is a chain
/// member that an inner moon absent from the system pushes (#1395): it
/// sets no lock, and the giant keeps [`ENVELOPED_K2_OVER_Q`].
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn host_k2_over_q(
    host: &Traced<SolarMass>,
    radius: &Traced<EarthRadius>,
    innermost: Moon,
    pushed: bool,
    age: &Traced<Gyr>,
    trace: &mut Trace,
) -> Result<Traced<K2OverQ>, SystemError> {
    if pushed {
        return Ok(trace.leaf(
            Code::of(codes::HOST_K2_OVER_Q),
            K2OverQ(ENVELOPED_K2_OVER_Q),
            Provenance::Imposed,
        )?);
    }
    let migration = Second(MIGRATION_AGES * Second::from(Year::from(*age.value())).0);
    let locked = tides::locked_k2_over_q(
        Kilogram::from(*host.value()),
        Metre::from(*radius.value()),
        orbiter(*host.value(), innermost),
        migration,
    );
    Ok(trace.record(
        Code::of(codes::HOST_K2_OVER_Q),
        K2OverQ(locked.min(MAX_HOST_K2_OVER_Q)),
        &[
            host.node(),
            radius.node(),
            innermost.0.node(),
            innermost.1.node(),
            age.node(),
        ],
    )?)
}

/// The equilibrium heat of the pair `inner`, `outer` under the giant's
/// `k2_over_q` ([`science::tides::pair_heat`]): the host's torque on the
/// inner moon only, none on the outer one.
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn pair_heat(
    host: &Traced<SolarMass>,
    radius: &Traced<EarthRadius>,
    k2_over_q: &Traced<K2OverQ>,
    inner: Moon,
    outer: Moon,
    trace: &mut Trace,
) -> Result<Traced<Watt>, SystemError> {
    let power = tides::pair_heat(
        Metre::from(*radius.value()),
        k2_over_q.value().0,
        orbiter(*host.value(), inner),
        orbiter(*host.value(), outer),
    );
    Ok(trace.record(
        Code::of(codes::RESONANCE_HEAT),
        power,
        &[
            host.node(),
            radius.node(),
            k2_over_q.node(),
            inner.0.node(),
            inner.1.node(),
            outer.0.node(),
            outer.1.node(),
        ],
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A light moon far out would ask a huge `k2/Q`: the cap holds.
    #[test]
    fn a_light_distant_moon_asks_the_cap() {
        let mut trace = Trace::new();
        macro_rules! leaf {
            ($code:expr, $v:expr) => {
                trace.leaf(Code::of($code), $v, Provenance::Input).unwrap()
            };
        }
        let host = leaf!("test.host", SolarMass(9.5e-4));
        let radius = leaf!("test.radius", EarthRadius(11.0));
        let mass = leaf!("test.mass", EarthMass(1e15 / 5.972e24));
        let axis_m = 20.0 * Metre::from(*radius.value()).0;
        let axis = leaf!(
            "test.axis",
            AstronomicalUnit(axis_m / science::constants::ASTRONOMICAL_UNIT.0)
        );
        let age = leaf!("test.age", Gyr(4.5));
        let mut k = |pushed| {
            host_k2_over_q(&host, &radius, (&mass, &axis), pushed, &age, &mut trace)
                .unwrap()
                .value()
                .0
        };
        assert_eq!(k(false), MAX_HOST_K2_OVER_Q);
        assert_eq!(k(true), ENVELOPED_K2_OVER_Q);
    }
}
