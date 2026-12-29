//! The spin of a planet: the primordial rotation period and obliquity,
//! drawn from the `spin` stream of the planet's trial seed, then what the
//! primary star's tides leave of it at the system's age ([`tidal`], #604):
//! the constant-phase-lag despinning of `science::tides`, and for a
//! despun body its end state. Obliquity damping and Cassini states are
//! not modelled: the drawn obliquity is kept.

use crate::archetype::{self, ArchetypePlacement, AskedRotation};
use crate::random::{log_uniform, normal, uniform};
use crate::{SystemError, Trial};
use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use science::constants::{
    DAY, EARTH_EQUATORIAL_RADIUS, EARTH_MASS_PARAMETER, GRAVITATIONAL_CONSTANT,
};
use science::heat::{TidalKind, k2_over_q};
use science::tides::{
    JUPITER_MOMENT_OF_INERTIA, ROCHE_BREAK_UP_FRACTION, SpinDown, Tide, pseudo_synchronous_ratio,
    spin_down,
};
use science::units::{
    Day, Degree, EarthMass, EarthRadius, Fraction, Kilogram, Metre, Radian, Second, Year,
};
use std::f64::consts::TAU;
use timeline::{
    Code, ContractError, NodeId, PlanetClass, Provenance, Seed, Spin, SpinState, Trace, Traced,
};

/// Cause codes of the spin's nodes.
mod codes {
    pub(crate) const ROTATION_PERIOD: &str = "system.draw.rotation-period";
    pub(crate) const BREAK_UP_FRACTION: &str = "system.draw.break-up-fraction";
    pub(crate) const OBLIQUITY: &str = "system.draw.obliquity";
    /// The rotation period the host's tides leave at the system's age.
    pub(crate) const TIDAL_PERIOD: &str = "system.tide.rotation-period";
    /// The rotation period at break-up, the fastest birth spin of a planet
    /// asked with its own day.
    pub(crate) const BREAK_UP_PERIOD: &str = "system.tide.break-up-period";
    /// The spin state the host's tides leave.
    pub(crate) const SPIN_STATE: &str = "system.tide.spin-state";
    /// The uniform the end state of a despun rocky body is drawn with.
    pub(crate) const CAPTURE_DRAW: &str = "system.tide.capture-draw";
    /// A synchronous moon's obliquity against its own orbit, 0: Cassini
    /// state 1, approximated (#1296).
    pub(crate) const CASSINI_OBLIQUITY: &str = "system.tide.cassini-obliquity";
}

/// Definition: the longitude that faces the host of a synchronous body,
/// 0°. A convention: the Moon's prime meridian is its mean sub-Earth
/// point (LRO Project and LGCWG 2008, "A Standardized Lunar Coordinate
/// System for the LRO", §6.1); physics fixes only the long axis, not
/// which end faces the host (study E1 Q6).
pub const SUBSTELLAR_LONGITUDE: Degree = Degree(0.0);

/// Calibration: the moment of inertia factor of every enveloped body,
/// Jupiter's ([`JUPITER_MOMENT_OF_INERTIA`]). Searched: values for Uranus,
/// Neptune and sub-Neptunes were not looked up (study E1, "Values that
/// would have to be calibrations" 2); Saturn's is 0.210 (NSSDCA).
const ENVELOPED_MOMENT_OF_INERTIA: f64 = JUPITER_MOMENT_OF_INERTIA;

/// Calibration: the chance that a despun rocky body is caught in the 3:2
/// resonance, by eccentricity, piecewise linear between `(e, P)` knots
/// and constant beyond the last: 0 to e = 0.06 (Ribas et al. 2016, A&A
/// 596, A111, p10: capture "rather unlikely" below 0.06, black below
/// 0.03 to 0.05 in Fig. 4 at triaxialities ≤ 1e-5), 0.37 at 0.10
/// (Makarov 2012, ApJ 752, 73, Fig. 8 left, 0.373), 1 from 0.20
/// (Makarov §3.2, capture "inevitable for 0.2 < e < 0.41"). Fitted by hand
/// on the two figures, read by pixel (study E1b §1–4); both assume a cold
/// mantle (τM = 500 yr). See `docs/science/tidal-locking.md`.
const CAPTURE_THREE_TWO: [(f64, f64); 3] = [(0.06, 0.0), (0.10, 0.37), (0.20, 1.0)];

/// Calibration: the chance that a despun rocky body is caught in the 2:1
/// resonance, as [`CAPTURE_THREE_TWO`]: 0 to e = 0.10 (Makarov 2012
/// Fig. 8, 0.031), 0.23 at 0.2056 (Makarov's abstract, his simulations of
/// a Mercury-like planet), 1 from 0.34 (Makarov §3.2, "inevitable for
/// 0.34 < e < 0.49"); above 0.49 the higher resonances are not modelled
/// and the body stays in 2:1 (study E1b §4).
const CAPTURE_TWO_ONE: [(f64, f64); 3] = [(0.10, 0.0), (0.2056, 0.23), (0.34, 1.0)];

/// Source: Kokubo & Genda 2010 (ApJL 714, L21) p19 table 2, realistic
/// model: the spin vector has three independent Gaussian components of
/// zero mean and `sigma = 0.41 omega_cr` (derived from the table).
const ROCKY_SIGMA_OVER_CRITICAL: f64 = 0.41;

/// Definition: draws of the rocky spin vector before the last one is
/// scaled below break-up; the rejection law (`|omega| >= omega_cr`) keeps
/// 88 % of draws, so reaching the cap has a probability below `1e-60`.
const ROCKY_MAX_DRAWS: usize = 64;

/// Definition: the fraction of the critical rate kept by the last draw
/// when the rejection reaches its cap, never reached in practice.
const ROCKY_FALLBACK_FRACTION: f64 = 0.99;

/// Definition: bounds of the giants' spin as a fraction `f` of the
/// break-up rate, log-uniform. A flattening of Bryan et al. 2018
/// (AJ 156, 100) p3 (mean 0.126) and Bryan et al. 2020 (factor 4 to 5
/// of variation, p1): a ratio of 5.7 holding 0.126 and the Solar
/// System's giants, Jupiter 0.30 and Saturn 0.40 included (derived; the
/// upper bound raised from 0.35 to hold Saturn, user, 2026-11-22).
const GIANT_FRACTION_RANGE: (f64, f64) = (0.07, 0.40);

/// Definition: the classes drawn with the giant law (a gas-accreting
/// spin); every other class takes the rocky law. Ice giants share it for
/// want of a sourced primordial spin (Uranus 0.17 and Neptune 0.16 lie
/// inside the range, derived), and so do mini-Neptunes (#478): no source
/// gives a sub-Neptune's primordial spin, the only datum being Kepler-51d
/// at 42 % of break-up or less (Lammers & Winn 2024, arXiv:2409.06697),
/// inside the range's bound with Uranus and Neptune.
pub fn is_giant(class: PlanetClass) -> bool {
    matches!(
        class,
        PlanetClass::GasGiant
            | PlanetClass::HotJupiter
            | PlanetClass::IceGiant
            | PlanetClass::MiniNeptune
    )
}

/// The classes of a planet that kept a hydrogen-helium envelope: a fluid
/// body for the tides, whose spin is capped at
/// [`ROCHE_BREAK_UP_FRACTION`] of break-up.
pub(crate) fn is_enveloped(class: PlanetClass) -> bool {
    is_giant(class) || class == PlanetClass::HotNeptune
}

/// Source: isotropic orientation, `p(eps) = sin(eps) / 2` on 0 to 180 deg
/// (Kokubo & Genda 2010 p11-12; Miguel & Brunini 2010, MNRAS 402, 1075),
/// by `eps = arccos(1 - 2u)`. Above 90 deg the spin is retrograde. For
/// giants this law is a Definition: no source gives their obliquity.
fn isotropic_obliquity(u: f64) -> Degree {
    Degree((1.0 - 2.0 * u).acos().to_degrees())
}

/// The rocky law's spin: the rotation period and the obliquity, the two
/// nodes the planet chain's climate reads and the placement keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RockySpin {
    pub rotation_period: Traced<Day>,
    pub obliquity: Traced<Degree>,
}

/// The break-up angular rate of a body, `sqrt(GM / R^3)`, in 1/s.
fn break_up_rate(mass: &Traced<EarthMass>, radius: EarthRadius) -> f64 {
    let gm = EARTH_MASS_PARAMETER * mass.value().0;
    let radius_metres = EARTH_EQUATORIAL_RADIUS.0 * radius.0;
    (gm / radius_metres.powi(3)).sqrt()
}

/// Records the break-up fraction `fraction` as a drawn leaf and the
/// period it gives for `critical`, from the fraction and `mass`.
fn record_period(
    fraction: f64,
    critical: f64,
    mass: &Traced<EarthMass>,
    trace: &mut Trace,
) -> Result<Traced<Day>, SystemError> {
    let fraction = Fraction::new(fraction).ok_or_else(|| {
        SystemError::Contract(ContractError::NotFinite {
            code: codes::BREAK_UP_FRACTION.to_owned(),
        })
    })?;
    let fraction = trace.leaf(
        Code::of(codes::BREAK_UP_FRACTION),
        fraction,
        Provenance::Drawn,
    )?;
    let period_seconds = std::f64::consts::TAU / (fraction.value().get() * critical);
    Ok(trace.record(
        Code::of(codes::ROTATION_PERIOD),
        Day(period_seconds / DAY.0),
        &[fraction.node(), mass.node()],
    )?)
}

/// The rocky law's spin of a planet of mass `mass` and radius `radius`,
/// from `seed.derive("spin")`: one 3-vector spin, its length (as a
/// fraction of break-up, the drawn leaf `system.draw.break-up-fraction`)
/// giving the period, recorded from it and the mass, its angle to the
/// orbit normal the obliquity. An archetype's obliquity or rotation
/// period replaces the drawn one (`Provenance::Input`), so asking one
/// never shifts the other. The obliquity is a function of the seed alone,
/// whatever the radius: the planet chain draws it from the formed radius
/// and the draw from the final one, with the same stream.
///
/// Rocky: Kokubo & Genda 2010, Gaussian spin vector of
/// `sigma = 0.41 omega_cr` with `omega_cr = sqrt(GM / R^3)`, redrawn
/// when `|omega| >= omega_cr` (Definition, from Miguel & Brunini 2010:
/// faster planets do not survive).
///
/// # Errors
///
/// The trace's.
pub(crate) fn rocky(
    archetype: Option<&ArchetypePlacement>,
    seed: Seed,
    mass: &Traced<EarthMass>,
    radius: EarthRadius,
    trace: &mut Trace,
) -> Result<RockySpin, SystemError> {
    let rotation_period = rocky_period(archetype, seed, mass, radius, trace)?;
    let (_, drawn_obliquity) = rocky_draw(&mut spin_stream(seed));
    let obliquity = record_obliquity(drawn_obliquity, archetype, trace)?;
    Ok(RockySpin {
        rotation_period,
        obliquity,
    })
}

/// The rocky law's rotation period of a planet of mass `mass` and radius
/// `radius`, from `seed.derive("spin")`: [`rocky`]'s period, without its
/// obliquity. The drawn break-up fraction is recorded as the leaf
/// `system.draw.break-up-fraction`, the period from it and the mass; an
/// archetype's rotation period is recorded instead, an input leaf. The
/// planet chain calls it with the formed radius, whether it draws the
/// obliquity too ([`rocky`]) or reads the placement's.
///
/// # Errors
///
/// The trace's.
pub(crate) fn rocky_period(
    archetype: Option<&ArchetypePlacement>,
    seed: Seed,
    mass: &Traced<EarthMass>,
    radius: EarthRadius,
    trace: &mut Trace,
) -> Result<Traced<Day>, SystemError> {
    if let Some(asked) = record_asked_day(archetype, trace)? {
        return Ok(asked);
    }
    let (fraction, _) = rocky_draw(&mut spin_stream(seed));
    record_period(fraction, break_up_rate(mass, radius), mass, trace)
}

/// The archetype's asked day, recorded as the input leaf of the rotation
/// period; `None` when it asks none.
fn record_asked_day(
    archetype: Option<&ArchetypePlacement>,
    trace: &mut Trace,
) -> Result<Option<Traced<Day>>, SystemError> {
    let asked = archetype.and_then(|placed| placed.rotation?.day());
    Ok(asked
        .map(|day| trace.leaf(Code::of(codes::ROTATION_PERIOD), day, Provenance::Input))
        .transpose()?)
}

/// The primordial spin of a planet of mass `mass` and radius `radius`
/// (the trial's own, which the traced mass cannot give).
///
/// Drawn from `seed.derive("spin")`: a planet that is not a giant
/// ([`is_giant`]) takes the rocky law ([`rocky`]), its rate capped at
/// [`ROCHE_BREAK_UP_FRACTION`] of break-up when it kept an envelope (a hot
/// Neptune, #478); a giant takes the obliquity then the rate fraction. The
/// rate as a fraction of break-up is the drawn leaf
/// (`system.draw.break-up-fraction`) and the period is recorded from it
/// and the mass. An archetype's day replaces the period, an input leaf.
///
/// Giant: `P = 2 pi R / (f v_break)`, `v_break = sqrt(GM / R)`, `f`
/// log-uniform on 0.07 to 0.40, below the cap.
pub(crate) fn spin(
    class: PlanetClass,
    mass: &Traced<EarthMass>,
    radius: EarthRadius,
    archetype: Option<&ArchetypePlacement>,
    seed: Seed,
    trace: &mut Trace,
) -> Result<RockySpin, SystemError> {
    let mut rng = spin_stream(seed);
    let (fraction, obliquity) = if is_giant(class) {
        let obliquity = isotropic_obliquity(uniform(&mut rng));
        let fraction = log_uniform(&mut rng, GIANT_FRACTION_RANGE.0, GIANT_FRACTION_RANGE.1);
        (fraction, obliquity)
    } else if is_enveloped(class) {
        let (fraction, obliquity) = rocky_draw(&mut rng);
        (fraction.min(ROCHE_BREAK_UP_FRACTION), obliquity)
    } else {
        return rocky(archetype, seed, mass, radius, trace);
    };
    let rotation_period = match record_asked_day(archetype, trace)? {
        Some(asked) => asked,
        None => record_period(fraction, break_up_rate(mass, radius), mass, trace)?,
    };
    let obliquity = record_obliquity(obliquity, archetype, trace)?;
    Ok(RockySpin {
        rotation_period,
        obliquity,
    })
}

/// The body whose spin the primary's tides brake.
pub(crate) struct Braked<'a> {
    /// The body's mass now.
    pub mass: &'a Traced<EarthMass>,
    pub radius: EarthRadius,
    /// Its moment of inertia factor `C / (M R²)`; `None` for an enveloped
    /// body, which takes [`ENVELOPED_MOMENT_OF_INERTIA`].
    pub moment_of_inertia: Option<f64>,
    /// Its tidal response.
    pub kind: TidalKind,
    /// The nodes its radius, moment of inertia and response come from.
    pub from: Vec<NodeId>,
}

/// Whether `trial`'s archetype asks its planet's day.
fn asks_day(trial: &Trial) -> bool {
    asked_rotation(trial).is_some_and(|rotation| rotation.day().is_some())
}

/// The rotation `trial`'s archetype asks, if any.
fn asked_rotation(trial: &Trial) -> Option<AskedRotation> {
    let id = trial.archetype.as_ref()?;
    archetype::placement(id)?.rotation
}

/// An archetype's asked day ([`AskedRotation::Day`], `primordial`'s period
/// then) is the day the planet has now, so no tide brakes it again (#1533).
/// It holds, `Free`, when a planet born at break-up, `sqrt(GM / R^3)`, still
/// turns at least that fast under the star's tides: a slower birth then left
/// it. A giant takes no lower limit for being fluid: a young, swollen one
/// would lose the day it is asked with no tide at work. Returns the spin to brake,
/// from break-up when a day is asked and `primordial` otherwise, and the
/// asked spin when it holds.
///
/// # Errors
///
/// The trace's.
pub(crate) fn asked_day(
    primordial: RockySpin,
    body: &Braked<'_>,
    trial: &Trial,
    trace: &mut Trace,
) -> Result<(RockySpin, Option<Spin>), SystemError> {
    if !asks_day(trial) {
        return Ok((primordial, None));
    }
    let day = primordial.rotation_period;
    let mass = Kilogram::from(*body.mass.value());
    let critical = (GRAVITATIONAL_CONSTANT * mass.0 / Metre::from(body.radius).0.powi(3)).sqrt();
    let mut from = vec![body.mass.node()];
    from.extend(&body.from);
    let fastest = Day(TAU / critical / DAY.0);
    let born = RockySpin {
        rotation_period: trace.record(Code::of(codes::BREAK_UP_PERIOD), fastest, &from)?,
        ..primordial
    };
    let left = tidal(born, body, trial, trace)?;
    let holds =
        *left.state.value() == SpinState::Free && left.rotation_period.value().0 <= day.value().0;
    let asked = holds.then_some(Spin {
        rotation_period: day,
        ..left
    });
    Ok((born, asked))
}

/// The spin the primary star's tides leave at the system's age to a body
/// born with `primordial` on `trial`'s orbit ([`spin_down`], Barnes 2017's
/// constant-phase-lag law with the body's `k2/Q`, its moment of inertia,
/// the primordial spin and obliquity, integrated from the system's birth
/// to `trial.age`):
///
/// - an enveloped body: `Free`, at the faster of the spin the tides left
///   and its pseudo-synchronous rate ([`pseudo_synchronous_ratio`]): a
///   fluid body never locks, nor turns slower than that rate;
/// - a rocky or icy body: one uniform `u` from
///   `trial.seed.derive("spin/capture")`, recorded as
///   `system.tide.capture-draw`, decides its captures at the crossings it
///   reached within the age. Crossing `2n` (born above it), it is caught
///   in 2:1 when `u` is below the 2:1 chance ([`CAPTURE_TWO_ONE`]);
///   reaching `1.5n` uncaught, in 3:2 when `u` is below the 2:1 chance
///   plus `(1 − P(2:1)) · P(3:2)` ([`CAPTURE_THREE_TWO`]), else it is
///   synchronous. Between the crossings, uncaught, it is `Free` at the
///   period the tides left; without a crossing, too. 5:2 and higher
///   resonances are not modelled;
/// - a body whose archetype asks a resonance
///   ([`AskedRotation::Resonance`], #1535) is held in it, an outcome the
///   archetype forces: its state is an imposed leaf, with no capture draw.
///
/// The state (`system.tide.spin-state`) derives from the primordial
/// spin, the masses, the orbit, the age, the body's nodes and the draw;
/// the period (`system.tide.rotation-period`) from the state and the
/// same nodes with the orbital period: a held state's period is
/// [`SpinState::period`]'s, exactly. The obliquity is kept.
///
/// # Errors
///
/// The trace's.
pub(crate) fn tidal(
    primordial: RockySpin,
    body: &Braked<'_>,
    trial: &Trial,
    trace: &mut Trace,
) -> Result<Spin, SystemError> {
    let host = trial.host_mass;
    let orbit = &trial.orbit;
    if let Some(AskedRotation::Resonance { spin, orbit: turns }) = asked_rotation(trial) {
        let state = SpinState::Resonant { spin, orbit: turns };
        let period = state
            .period(*orbit.period.value())
            .expect("a resonance holds the period");
        let state = trace.leaf(Code::of(codes::SPIN_STATE), state, Provenance::Imposed)?;
        let rotation_period = trace.record(
            Code::of(codes::TIDAL_PERIOD),
            period,
            &[state.node(), orbit.period.node()],
        )?;
        return Ok(Spin {
            rotation_period,
            obliquity: primordial.obliquity,
            state,
        });
    }
    let e = orbit.eccentricity.value().get();
    let tide = Tide {
        host: Kilogram::from(*host.value()),
        mass: Kilogram::from(*body.mass.value()),
        radius: Metre::from(body.radius),
        moment_of_inertia: body
            .moment_of_inertia
            .unwrap_or(ENVELOPED_MOMENT_OF_INERTIA),
        k2_over_q: k2_over_q(body.kind),
        semi_major_axis: Metre::from(*orbit.semi_major_axis.value()),
        eccentricity: e,
        obliquity: Radian::from(*primordial.obliquity.value()),
    };
    let age = Second::from(Year::from(*trial.age.value()));
    let mut from = vec![
        primordial.rotation_period.node(),
        primordial.obliquity.node(),
        body.mass.node(),
        host.node(),
        orbit.semi_major_axis.node(),
        orbit.eccentricity.node(),
        trial.age.node(),
    ];
    from.extend(&body.from);
    let orbital = *orbit.period.value();
    let initial = Second::from(*primordial.rotation_period.value());
    let left = spin_down(&tide, initial, age);
    let (state, period) = if body.kind == TidalKind::Enveloped {
        // A fluid body never turns slower than its pseudo-synchronous rate.
        let pseudo = Day(orbital.0 / pseudo_synchronous_ratio(e));
        let period = match left {
            SpinDown::Spinning(period) => Day((period.0 / DAY.0).min(pseudo.0)),
            SpinDown::Despun => pseudo,
        };
        (SpinState::Free, period)
    } else {
        // The rate in units of the mean motion, at birth and at the age.
        let n = tide.mean_motion();
        let born_above_2n = TAU / initial.0 > 2.0 * n;
        let crossed_2n = born_above_2n
            && match left {
                SpinDown::Spinning(period) => TAU / period.0 <= 2.0 * n,
                SpinDown::Despun => true,
            };
        let despun = left == SpinDown::Despun;
        if crossed_2n || despun {
            let mut rng = ChaCha8Rng::seed_from_u64(trial.seed.derive("spin/capture").get());
            let draw = uniform(&mut rng);
            let fraction = Fraction::new(draw).expect("a uniform is a fraction");
            let leaf = trace.leaf(Code::of(codes::CAPTURE_DRAW), fraction, Provenance::Drawn)?;
            from.push(leaf.node());
            let two_one = if crossed_2n {
                ramp(&CAPTURE_TWO_ONE, e)
            } else {
                0.0
            };
            let three_two = (1.0 - two_one) * ramp(&CAPTURE_THREE_TWO, e);
            let state = if draw < two_one {
                SpinState::Resonant { spin: 2, orbit: 1 }
            } else if despun && draw < two_one + three_two {
                SpinState::Resonant { spin: 3, orbit: 2 }
            } else if despun {
                SpinState::Synchronous {
                    substellar_longitude: SUBSTELLAR_LONGITUDE,
                }
            } else {
                SpinState::Free
            };
            let period = match (state.period(orbital), left) {
                (Some(held), _) => held,
                (None, SpinDown::Spinning(period)) => Day(period.0 / DAY.0),
                (None, SpinDown::Despun) => unreachable!("a despun rocky body is held"),
            };
            (state, period)
        } else {
            let SpinDown::Spinning(period) = left else {
                unreachable!("not despun")
            };
            (SpinState::Free, Day(period.0 / DAY.0))
        }
    };
    let state = trace.record(Code::of(codes::SPIN_STATE), state, &from)?;
    let mut period_from = vec![state.node(), orbit.period.node()];
    period_from.extend(from);
    let rotation_period = trace.record(Code::of(codes::TIDAL_PERIOD), period, &period_from)?;
    Ok(Spin {
        rotation_period,
        obliquity: primordial.obliquity,
        state,
    })
}

/// The obliquity a moon's spin publishes and the tilt its climate reads
/// against its planet's orbit round the star. A planet keeps its own for
/// both. A synchronous moon's obliquity against its own orbit is 0
/// (`system.tide.cassini-obliquity`, from its spin state): an
/// approximation of Cassini state 1, Titan's pole being at 0.3° (Stiles
/// et al. 2008, AJ 135, 1669, abstract; it "closely follows but departs
/// slightly from a Cassini state", § 6). Its equator then lies in its
/// orbit, at its orbit's inclination to the planet's orbit (the planet's
/// obliquity, the moon orbiting in its equator), the tilt its seasons
/// read. A moon the tides left unlocked keeps its drawn obliquity for
/// both, its node against its orbit being undrawn: an approximation.
///
/// # Errors
///
/// The trace's.
pub(crate) fn moon_tilt(
    spin: Spin,
    trial: &Trial,
    trace: &mut Trace,
) -> Result<(Spin, Traced<Degree>), SystemError> {
    let synchronous = matches!(spin.state.value(), SpinState::Synchronous { .. });
    if trial.heliocentric.is_none() || !synchronous {
        let tilt = spin.obliquity;
        return Ok((spin, tilt));
    }
    let obliquity = trace.record(
        Code::of(codes::CASSINI_OBLIQUITY),
        Degree(0.0),
        &[spin.state.node()],
    )?;
    Ok((Spin { obliquity, ..spin }, trial.orbit.inclination))
}

/// The primordial spin of a placement the planet chain did not carry
/// (the tests' classifiers, which keep no chain): `Free`, an imposed
/// leaf. Only the chain has the structure a rocky body's tides need;
/// outside the tests such a placement is refused
/// (`SystemError::SpinWithoutChain`).
///
/// # Errors
///
/// The trace's.
#[cfg(test)]
pub(crate) fn untided(primordial: RockySpin, trace: &mut Trace) -> Result<Spin, SystemError> {
    let state = trace.leaf(
        Code::of(codes::SPIN_STATE),
        SpinState::Free,
        Provenance::Imposed,
    )?;
    Ok(Spin {
        rotation_period: primordial.rotation_period,
        obliquity: primordial.obliquity,
        state,
    })
}

/// The value at `e` of the piecewise linear ramp through `knots` (`(e, P)`,
/// increasing in `e`): the first knot's below it, the last's beyond it.
pub(crate) fn ramp(knots: &[(f64, f64)], e: f64) -> f64 {
    let (first, last) = (knots[0], knots[knots.len() - 1]);
    if e <= first.0 {
        return first.1;
    }
    knots
        .windows(2)
        .find(|pair| e <= pair[1].0)
        .map_or(last.1, |pair| {
            let ((e0, p0), (e1, p1)) = (pair[0], pair[1]);
            p0 + (p1 - p0) * (e - e0) / (e1 - e0)
        })
}

/// The spin stream of a trial seed.
fn spin_stream(seed: Seed) -> ChaCha8Rng {
    ChaCha8Rng::seed_from_u64(seed.derive("spin").get())
}

/// The rocky law's draw: the spin rate as a fraction of break-up and the
/// obliquity, from one 3-vector.
fn rocky_draw(rng: &mut ChaCha8Rng) -> (f64, Degree) {
    // The vector is drawn in units of `omega_cr`, so that neither the
    // mass nor the radius touches the draw: the obliquity is a function
    // of the seed alone, the same for every non-giant class.
    let mut vector = [0.0_f64; 3];
    for _ in 0..ROCKY_MAX_DRAWS {
        vector = [
            ROCKY_SIGMA_OVER_CRITICAL * normal(rng),
            ROCKY_SIGMA_OVER_CRITICAL * normal(rng),
            ROCKY_SIGMA_OVER_CRITICAL * normal(rng),
        ];
        if length(vector) < 1.0 {
            break;
        }
    }
    let rate = length(vector);
    if rate >= 1.0 {
        let scale = ROCKY_FALLBACK_FRACTION / rate;
        vector = vector.map(|component| component * scale);
    }
    let rate = length(vector);
    let obliquity = Degree((vector[2] / rate).clamp(-1.0, 1.0).acos().to_degrees());
    (rate, obliquity)
}

/// The obliquity leaf: the archetype's asked one (`Input`), or `drawn`.
fn record_obliquity(
    drawn: Degree,
    archetype: Option<&ArchetypePlacement>,
    trace: &mut Trace,
) -> Result<Traced<Degree>, SystemError> {
    Ok(match archetype.and_then(|placed| placed.obliquity) {
        Some(asked) => trace.leaf(Code::of(codes::OBLIQUITY), asked, Provenance::Input)?,
        None => trace.leaf(Code::of(codes::OBLIQUITY), drawn, Provenance::Drawn)?,
    })
}

fn length(vector: [f64; 3]) -> f64 {
    vector
        .iter()
        .map(|component| component * component)
        .sum::<f64>()
        .sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ArchetypeId;
    use crate::archetype::placement;
    use science::constants::EARTH_MASSES_PER_JUPITER_MASS;
    use timeline::Origin;

    const SAMPLES: u64 = 2_000;

    fn earth(trace: &mut Trace) -> Traced<EarthMass> {
        trace
            .leaf(Code::of("test.mass"), EarthMass(1.0), Provenance::Input)
            .unwrap()
    }

    fn jupiter(trace: &mut Trace) -> Traced<EarthMass> {
        trace
            .leaf(
                Code::of("test.mass"),
                EarthMass(EARTH_MASSES_PER_JUPITER_MASS),
                Provenance::Input,
            )
            .unwrap()
    }

    fn draw(class: PlanetClass, seed: u64) -> (RockySpin, Trace) {
        let mut trace = Trace::new();
        let (mass, radius) = match class {
            PlanetClass::GasGiant | PlanetClass::HotJupiter | PlanetClass::IceGiant => {
                (jupiter(&mut trace), EarthRadius(11.2))
            }
            _ => (earth(&mut trace), EarthRadius(1.0)),
        };
        let spin = spin(class, &mass, radius, None, Seed::new(seed), &mut trace).unwrap();
        (spin, trace)
    }

    /// Break-up period of a body, in days.
    fn break_up_days(mass: f64, radius: f64, power: i32) -> f64 {
        let (gm, r) = (
            EARTH_MASS_PARAMETER * mass,
            EARTH_EQUATORIAL_RADIUS.0 * radius,
        );
        std::f64::consts::TAU * (r.powi(power) / gm).sqrt() / DAY.0
    }

    #[test]
    fn the_rocky_obliquity_depends_only_on_the_seed() {
        let classes = [
            PlanetClass::Rocky,
            PlanetClass::SuperEarth,
            PlanetClass::OceanWorld,
            PlanetClass::SteamWorld,
        ];
        let obliquity = |class, mass: f64, radius: f64, seed: u64| {
            let mut trace = Trace::new();
            let mass = trace
                .leaf(Code::of("test.mass"), EarthMass(mass), Provenance::Input)
                .unwrap();
            spin(
                class,
                &mass,
                EarthRadius(radius),
                None,
                Seed::new(seed),
                &mut trace,
            )
            .unwrap()
            .obliquity
            .value()
            .0
        };
        for seed in 0..200 {
            let reference = obliquity(PlanetClass::Rocky, 1.0, 1.0, seed);
            for class in classes {
                for mass in [0.1, 1.0, 5.0] {
                    for radius in [0.5, 1.0, 1.643, 2.5] {
                        assert_eq!(obliquity(class, mass, radius, seed), reference);
                    }
                }
            }
        }
    }

    #[test]
    fn rocky_obliquity_is_isotropic_over_the_half_turn() {
        let obliquities: Vec<f64> = (0..SAMPLES)
            .map(|seed| draw(PlanetClass::Rocky, seed).0.obliquity.value().0)
            .collect();
        let mean = obliquities.iter().sum::<f64>() / SAMPLES as f64;
        let retrograde = obliquities.iter().filter(|&&e| e > 90.0).count() as f64;
        assert!((mean - 90.0).abs() < 2.0, "mean {mean}");
        assert!((retrograde / SAMPLES as f64 - 0.5).abs() < 0.04);
        assert!(obliquities.iter().all(|e| (0.0..=180.0).contains(e)));
    }

    #[test]
    fn rocky_rate_follows_the_gaussian_vector_below_break_up() {
        let periods: Vec<f64> = (0..SAMPLES)
            .map(|seed| {
                draw(PlanetClass::SuperEarth, seed)
                    .0
                    .rotation_period
                    .value()
                    .0
            })
            .collect();
        let critical = break_up_days(1.0, 1.0, 3);
        assert!(periods.iter().all(|&p| p > critical), "above break-up");
        // Mean rate of the truncated Maxwell law: the rate is 2 pi / P.
        let mean_rate = periods.iter().map(|p| critical / p).sum::<f64>() / SAMPLES as f64;
        // Untruncated mean 1.596 sigma = 0.654; the truncation lowers it.
        assert!((0.55..0.66).contains(&mean_rate), "mean rate {mean_rate}");
    }

    #[test]
    fn giant_period_stays_in_the_fraction_range() {
        let slow = break_up_days(EARTH_MASSES_PER_JUPITER_MASS, 11.2, 3) / 0.07;
        let fast = break_up_days(EARTH_MASSES_PER_JUPITER_MASS, 11.2, 3) / 0.40;
        for seed in 0..SAMPLES {
            let (spin, _) = draw(PlanetClass::GasGiant, seed);
            let period = spin.rotation_period.value().0;
            assert!(period >= fast * 0.999 && period <= slow * 1.001, "{period}");
            let obliquity = spin.obliquity.value().0;
            assert!((0.0..=180.0).contains(&obliquity));
        }
    }

    #[test]
    fn giant_fraction_is_log_uniform() {
        let ln_mean = (0..SAMPLES)
            .map(|seed| {
                let period = draw(PlanetClass::IceGiant, seed)
                    .0
                    .rotation_period
                    .value()
                    .0;
                (break_up_days(EARTH_MASSES_PER_JUPITER_MASS, 11.2, 3) / period).ln()
            })
            .sum::<f64>()
            / SAMPLES as f64;
        let expected = (0.07_f64.ln() + 0.40_f64.ln()) / 2.0;
        assert!((ln_mean - expected).abs() < 0.04, "{ln_mean} vs {expected}");
    }

    #[test]
    fn hot_jupiters_take_the_giant_law_and_others_the_rocky_one() {
        // A giant period is far above break-up (f <= 0.40); a rocky one
        // can come close to it. Same stream, same mass: only the law differs.
        let giant = draw(PlanetClass::HotJupiter, 7).0;
        let ratio =
            break_up_days(EARTH_MASSES_PER_JUPITER_MASS, 11.2, 3) / giant.rotation_period.value().0;
        assert!((0.07..=0.40).contains(&ratio) || (ratio - 0.40).abs() < 1e-9);
        let fast_rocky = (0..SAMPLES)
            .map(|seed| {
                draw(PlanetClass::OceanWorld, seed)
                    .0
                    .rotation_period
                    .value()
                    .0
            })
            .fold(f64::INFINITY, f64::min);
        assert!(fast_rocky < break_up_days(1.0, 1.0, 3) / 0.40);
    }

    #[test]
    fn an_archetype_obliquity_is_kept_as_input_without_moving_the_period() {
        let id = ArchetypeId(Code::new("mercury-like".to_string()).unwrap());
        let archetype = placement(&id).unwrap();
        let mut trace = Trace::new();
        let mass = earth(&mut trace);
        let asked = spin(
            PlanetClass::Rocky,
            &mass,
            EarthRadius(1.0),
            Some(archetype),
            Seed::new(5),
            &mut trace,
        )
        .unwrap();
        let free = draw(PlanetClass::Rocky, 5).0;
        assert_eq!(asked.obliquity.value().0, archetype.obliquity.unwrap().0);
        assert_eq!(asked.rotation_period.value(), free.rotation_period.value());
        let node = trace.node(asked.obliquity.node()).unwrap();
        assert!(matches!(node.origin, Origin::Leaf(Provenance::Input)));
    }

    #[test]
    fn an_archetype_day_is_an_input_and_keeps_the_obliquity() {
        // Source: the NASA fact sheets' periods and obliquities to the orbit,
        // but Saturn's period (Mankovich et al. 2019) and Uranus's (Lamy et
        // al. 2025); the obliquities rounded as the archetypes hold them.
        for (id, class, hours, tilt) in [
            ("earth-like", PlanetClass::Rocky, 23.9345, 23.44),
            ("mars-like", PlanetClass::Rocky, 24.6229, 25.19),
            ("venus-like", PlanetClass::RunawayGreenhouse, 5832.6, 177.36),
            ("jupiter-like", PlanetClass::GasGiant, 9.925, 3.1),
            ("saturn-like", PlanetClass::GasGiant, 10.5606, 26.7),
            ("uranus-like", PlanetClass::IceGiant, 17.2479, 97.77),
            ("neptune-like", PlanetClass::IceGiant, 16.11, 28.3),
        ] {
            let archetype = placement(&ArchetypeId(Code::of(id))).unwrap();
            let mut trace = Trace::new();
            let mass = earth(&mut trace);
            let spin = spin(
                class,
                &mass,
                EarthRadius(1.0),
                Some(archetype),
                Seed::new(5),
                &mut trace,
            )
            .unwrap();
            let day = spin.rotation_period;
            assert!((day.value().0 * 24.0 - hours).abs() < 1e-4, "{id}: {day:?}");
            assert_eq!(*spin.obliquity.value(), Degree(tilt));
            let node = trace.node(day.node()).unwrap();
            assert!(matches!(node.origin, Origin::Leaf(Provenance::Input)));
        }
    }

    #[test]
    fn a_drawn_obliquity_is_a_drawn_leaf_and_the_period_is_computed() {
        let (spin, trace) = draw(PlanetClass::Rocky, 3);
        let node = trace.node(spin.obliquity.node()).unwrap();
        assert!(matches!(node.origin, Origin::Leaf(Provenance::Drawn)));
        assert_eq!(node.code, Code::of(codes::OBLIQUITY));
        let period = trace.node(spin.rotation_period.node()).unwrap();
        assert_eq!(period.code, Code::of(codes::ROTATION_PERIOD));
        let Origin::Derived { from } = &period.origin else {
            panic!("{:?}", period.origin);
        };
        let fraction = trace.node(from[0]).unwrap();
        assert_eq!(fraction.code, Code::of(codes::BREAK_UP_FRACTION));
        assert!(matches!(fraction.origin, Origin::Leaf(Provenance::Drawn)));
    }

    #[test]
    fn the_same_seed_gives_the_same_spin() {
        assert_eq!(
            draw(PlanetClass::Rocky, 9).0.rotation_period.value(),
            draw(PlanetClass::Rocky, 9).0.rotation_period.value()
        );
    }

    fn rocky_of(seed: u64, archetype: Option<&ArchetypePlacement>) -> (RockySpin, Trace) {
        let mut trace = Trace::new();
        let mass = earth(&mut trace);
        let spin = spin(
            PlanetClass::Rocky,
            &mass,
            EarthRadius(1.0),
            archetype,
            Seed::new(seed),
            &mut trace,
        )
        .unwrap();
        (spin, trace)
    }

    /// Invariant: `rocky` draws the value and the nodes `spin` draws for a
    /// rocky planet from the same seed and radius, bit for bit.
    #[test]
    fn rocky_is_the_spin_of_a_rocky_planet() {
        let id = ArchetypeId(Code::new("earth-like".to_string()).unwrap());
        for archetype in [None, Some(placement(&id).unwrap())] {
            for seed in 0..20 {
                let mut trace = Trace::new();
                let mass = earth(&mut trace);
                let alone = rocky(
                    archetype,
                    Seed::new(seed),
                    &mass,
                    EarthRadius(1.0),
                    &mut trace,
                )
                .unwrap();
                let drawn = rocky_of(seed, archetype).0;
                assert_eq!(
                    alone.obliquity.value().0.to_bits(),
                    drawn.obliquity.value().0.to_bits(),
                    "seed {seed}"
                );
                assert_eq!(
                    alone.rotation_period.value().0.to_bits(),
                    drawn.rotation_period.value().0.to_bits(),
                    "seed {seed}"
                );
                let node = trace.node(alone.obliquity.node()).unwrap();
                assert_eq!(node.code, Code::of(codes::OBLIQUITY));
            }
        }
    }

    /// The end states of a despun rocky body by eccentricity, study E1b
    /// §4's table (rounded to 0.001): P(1:1), P(3:2), P(2:1).
    #[test]
    fn the_capture_ramps_give_the_end_states_of_study_e1b() {
        for (e, synchronous, three_two, two_one) in [
            (0.0, 1.0, 0.0, 0.0),
            (0.06, 1.0, 0.0, 0.0),
            (0.08, 0.815, 0.185, 0.0),
            (0.10, 0.63, 0.37, 0.0),
            (0.15, 0.281, 0.610, 0.109),
            (0.2056, 0.0, 0.77, 0.23),
            (0.25, 0.0, 0.516, 0.484),
            (0.30, 0.0, 0.230, 0.770),
            (0.34, 0.0, 0.0, 1.0),
            (0.6, 0.0, 0.0, 1.0),
        ] {
            let p21 = ramp(&CAPTURE_TWO_ONE, e);
            let p32 = (1.0 - p21) * ramp(&CAPTURE_THREE_TWO, e);
            let p11 = 1.0 - p21 - p32;
            for (got, want) in [(p11, synchronous), (p32, three_two), (p21, two_one)] {
                assert!((got - want).abs() < 1.5e-3, "e {e}: {got} vs {want}");
            }
        }
    }

    #[test]
    fn mini_neptunes_take_the_giant_law_and_hot_neptunes_stay_below_the_roche_break_up() {
        // #478: a mini-Neptune's rate is a giant's, 0.07 to 0.40 of
        // break-up; a hot Neptune keeps the rocky law, capped at
        // sqrt(8/27).
        let critical = break_up_days(5.0, 2.5, 3);
        let mut capped = 0;
        for seed in 0..SAMPLES {
            let rate = |class| {
                let mut trace = Trace::new();
                let mass = trace
                    .leaf(Code::of("test.mass"), EarthMass(5.0), Provenance::Input)
                    .unwrap();
                let spin = spin(
                    class,
                    &mass,
                    EarthRadius(2.5),
                    None,
                    Seed::new(seed),
                    &mut trace,
                )
                .unwrap();
                critical / spin.rotation_period.value().0
            };
            let mini = rate(PlanetClass::MiniNeptune);
            assert!((0.07 - 1e-9..=0.40 + 1e-9).contains(&mini), "{mini}");
            let hot = rate(PlanetClass::HotNeptune);
            assert!(hot <= ROCHE_BREAK_UP_FRACTION + 1e-12, "{hot}");
            capped += usize::from((hot - ROCHE_BREAK_UP_FRACTION).abs() < 1e-12);
        }
        // Study E1 Q5: 57 % of rocky-law draws exceed the bound.
        let share = capped as f64 / SAMPLES as f64;
        assert!((share - 0.57).abs() < 0.04, "{share}");
    }

    /// Invariant: the period follows the radius given, the obliquity does
    /// not (a steam world's formed radius against its final one).
    #[test]
    fn the_period_follows_the_radius_given_and_the_obliquity_does_not() {
        let spin_at = |radius: f64| {
            let mut trace = Trace::new();
            let mass = earth(&mut trace);
            rocky(None, Seed::new(11), &mass, EarthRadius(radius), &mut trace).unwrap()
        };
        let (formed, inflated) = (spin_at(1.0), spin_at(1.3));
        assert_ne!(
            formed.rotation_period.value().0,
            inflated.rotation_period.value().0
        );
        assert_eq!(
            formed.obliquity.value().0.to_bits(),
            inflated.obliquity.value().0.to_bits()
        );
    }
}
