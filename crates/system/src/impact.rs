//! The giant-impact moon of a rocky planet and the spin it leaves (#1297,
//! fixes #953): the moon is drawn on `trial.seed.derive("moons/impact")`,
//! born just outside the Roche limit, migrated out by the planet's
//! constant-Q tides over the system's age, and the planet's spin braked
//! by conserving the system's angular momentum.
//!
//! The star's own braking is not added on top of the moon's: a departure,
//! at most 0.65 % of the spin at 1 au (study E1). The obliquity stays the
//! primordial draw's.

use crate::random::{log_uniform, uniform};
use crate::spin::{RockySpin, ramp};
use crate::{SystemError, Trial};
use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use science::constants::{DAY, GRAVITATIONAL_CONSTANT};
use science::heat::ROCKY_K2_OVER_Q;
use science::orbit::{Rigidity, hill_radius, roche_limit};
use science::tides::{
    PROGRADE_STABLE_HILL_FRACTION, corotation_axis, max_moon_mass, migrated_axis,
};
use science::units::{
    AstronomicalUnit, Day, EarthMass, EarthRadius, Fraction, Kilogram, KilogramPerCubicMetre,
    Metre, Second, Year,
};
use std::f64::consts::TAU;
use timeline::{Code, NodeId, Provenance, Seed, Spin, SpinState, Trace, Traced};

/// Cause codes of the impact moon's nodes.
mod codes {
    /// The uniform that decides whether the planet has an impact moon.
    pub(crate) const ODDS_DRAW: &str = "system.moons.impact-odds-draw";
    /// The uniform that decides whether the impact moon is massive.
    pub(crate) const MASSIVE_DRAW: &str = "system.moons.impact-massive-draw";
    /// The moon's mass as a share of the planet's.
    pub(crate) const MASS_RATIO: &str = "system.moons.impact-mass-ratio";
    /// The uniform the post-impact angular momentum is drawn with.
    pub(crate) const MOMENTUM_DRAW: &str = "system.moons.impact-momentum-draw";
    /// The spin state the impact moon leaves, the moon kept.
    pub(crate) const SPIN_STATE: &str = "system.moons.impact-spin-state";
    /// The spin state of a planet whose impact moon spiralled in.
    pub(crate) const FELL: &str = "system.moons.impact-fell";
    /// The spin state of a planet whose impact moon escaped past the reach.
    pub(crate) const ESCAPED: &str = "system.moons.impact-escaped";
    /// The rotation period the impact moon leaves.
    pub(crate) const PERIOD: &str = "system.moons.impact-rotation-period";
}

/// Source: the share of rocky planets with an impact satellite, 1/2
/// (Elser et al. 2011, Icarus 214, 357, any satellite), before
/// [`ODDS_RADIUS_RAMP`].
const IMPACT_MOON_ODDS: f64 = 0.5;

/// Source: impact moons form round planets up to 1.3 R⊕ and not above
/// 1.6 R⊕, whose impacts vaporise the disc (Nakajima et al. 2022, Nat.
/// Commun. 13, 568). Calibration: the linear shape between, decided by the
/// user 2026-12-13 (#1297). `(radius in R⊕, factor on the odds)` knots.
const ODDS_RADIUS_RAMP: [(f64, f64); 2] = [(1.3, 1.0), (1.6, 0.0)];

/// Source: the share of impact moons above half a lunar mass, 15/88
/// (Elser et al. 2011).
const MASSIVE_ODDS: f64 = 15.0 / 88.0;

/// Source: the mass ratio of half a lunar mass round the Earth, 0.0062,
/// Elser et al. 2011's cut between light and massive moons.
const MASSIVE_RATIO_FLOOR: f64 = 0.0062;

/// The largest mass ratio of a massive moon, by planet radius: 0.06 from
/// 0.4 R⊕ (Source: Elser et al. 2011's cut; Barr & Bruck Syal 2017, MNRAS
/// 466, 4868), 0.15 below 0.25 R⊕ (Source: Charon, Canup 2005, Science
/// 307, 546). Calibration: the linear ramp between, decided by the user
/// 2026-12-13 (#1297), as legacy's SMALL_WORLD/LARGE_WORLD.
/// `(radius in R⊕, ratio)` knots.
const MASSIVE_RATIO_CEILING: [(f64, f64); 2] = [(0.25, 0.15), (0.4, 0.06)];

/// Calibration: the smallest mass ratio of a light moon, 0.001, decided by
/// the user 2026-12-13 (#1297).
const LIGHT_RATIO_FLOOR: f64 = 0.001;

/// Calibration: the impact moon's density for its Roche limit, 3300 kg/m³,
/// anchored on the Moon's 3344 (JPL), decided by the user 2026-12-13
/// (#1297).
const MOON_DENSITY: KilogramPerCubicMetre = KilogramPerCubicMetre(3300.0);

/// Source: an impact moon accretes at 1.3 fluid Roche limits (Kokubo et
/// al. 2000, Icarus 148, 419, via Elser et al. 2011).
const BIRTH_ROCHE_FACTOR: f64 = 1.3;

/// Source: the post-impact angular momentum, 1.0 to 1.1 times the
/// Earth-Moon system's (Canup 2008 via Elser et al. 2011 §1, "L∼1.1 LEM";
/// Ćuk et al. 2016; Meier et al. 2024; Rufu & Canup 2020), drawn uniform.
const MOMENTUM_RANGE: (f64, f64) = (1.0, 1.1);

/// Calibration: the Earth-Moon angular momentum as a share of the Earth's
/// `C ω_cr` (`ω_cr = √(GM/R³)`), 0.352, so that every planet's draw scales
/// with its critical spin; decided by the user 2026-12-13 (#1297).
const EARTH_MOON_MOMENTUM_OVER_CRITICAL: f64 = 0.352;

/// The impact moon a planet keeps, round it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ImpactMoon {
    pub mass: EarthMass,
    pub axis: AstronomicalUnit,
}

/// The formed planet whose impact moon is drawn.
pub(crate) struct Body<'a> {
    pub mass: &'a Traced<EarthMass>,
    pub radius: EarthRadius,
    /// Its moment of inertia factor `C / (M R²)`.
    pub moment_of_inertia: f64,
    /// Its bulk density, for the moon's Roche limit.
    pub density: KilogramPerCubicMetre,
    /// The nodes its radius, moment of inertia and density come from.
    pub from: Vec<NodeId>,
}

/// The four uniforms of the impact stream, in their fixed order, and the
/// mass ratio `q` they give; `None` when the planet has no impact moon.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Draw {
    odds: f64,
    massive: f64,
    ratio: f64,
    momentum: f64,
}

/// The impact draw of a planet of `radius` from `seed.derive("moons/impact")`:
/// the odds ([`IMPACT_MOON_ODDS`] × [`ODDS_RADIUS_RAMP`]), then massive or
/// light ([`MASSIVE_ODDS`]), the mass ratio log-uniform on its range, then
/// the momentum's uniform. Always drawn in that order, so that the planet
/// chain and the model's re-run give the same moon.
fn draw(seed: Seed, radius: EarthRadius) -> Option<Draw> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed.derive("moons/impact").get());
    let odds = uniform(&mut rng);
    let massive = uniform(&mut rng);
    let ratio = if massive < MASSIVE_ODDS {
        let ceiling = ramp(&MASSIVE_RATIO_CEILING, radius.0);
        log_uniform(&mut rng, MASSIVE_RATIO_FLOOR, ceiling)
    } else {
        log_uniform(&mut rng, LIGHT_RATIO_FLOOR, MASSIVE_RATIO_FLOOR)
    };
    let momentum = uniform(&mut rng);
    (odds < IMPACT_MOON_ODDS * ramp(&ODDS_RADIUS_RAMP, radius.0)).then_some(Draw {
        odds,
        massive,
        ratio,
        momentum,
    })
}

/// The planet the moon brakes, in SI units.
#[derive(Clone, Copy, Debug)]
struct Planet {
    mass: Kilogram,
    radius: Metre,
    /// `C = MoI · M · R²`, kg m².
    inertia: f64,
    density: KilogramPerCubicMetre,
}

impl Planet {
    /// The mean motion of a moon at `axis`, `√(GM / a³)` (the planet's
    /// mass alone, as `corotation_axis`).
    fn mean_motion(self, axis: Metre) -> f64 {
        (GRAVITATIONAL_CONSTANT * self.mass.0 / axis.0.powi(3)).sqrt()
    }

    /// The orbital angular momentum of a moon of `moon` at `axis`,
    /// `m √(G M a)`.
    fn orbital(self, moon: Kilogram, axis: Metre) -> f64 {
        moon.0 * (GRAVITATIONAL_CONSTANT * self.mass.0 * axis.0).sqrt()
    }

    /// The angular momentum the impact leaves for a momentum uniform `u`:
    /// [`MOMENTUM_RANGE`] × [`EARTH_MOON_MOMENTUM_OVER_CRITICAL`] × `C ω_cr`.
    fn momentum(self, u: f64) -> f64 {
        let critical = (GRAVITATIONAL_CONSTANT * self.mass.0 / self.radius.0.powi(3)).sqrt();
        let factor = MOMENTUM_RANGE.0 + (MOMENTUM_RANGE.1 - MOMENTUM_RANGE.0) * u;
        factor * EARTH_MOON_MOMENTUM_OVER_CRITICAL * self.inertia * critical
    }

    /// The moon's birth orbit, [`BIRTH_ROCHE_FACTOR`] fluid Roche limits.
    fn birth_axis(self) -> Metre {
        Metre(
            BIRTH_ROCHE_FACTOR
                * roche_limit(self.radius, self.density, MOON_DENSITY, Rigidity::Fluid).0,
        )
    }
}

/// Where the impact moon ends and the planet's spin rate (rad/s).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Outcome {
    /// The planet spun slower than the moon's birth orbit: the moon spiralled
    /// in and gave its angular momentum back.
    Fell { rate: f64 },
    /// The moon migrated past the reach and was lost; the rate is the
    /// planet's when the moon crossed it.
    Escaped { rate: f64 },
    /// The moon kept, still migrating.
    Free { rate: f64, axis: Metre },
    /// The moon stopped where the planet's spin equals its mean motion.
    Corotating { rate: f64, axis: Metre },
}

/// The moon of mass ratio `ratio` born with the system's angular momentum
/// `total` (kg m² s⁻¹) round `planet`, after `age` of constant-Q tides
/// (`migrated_axis`, rocky `k2/Q`), lost past `reach`.
fn evolve(ratio: f64, total: f64, planet: Planet, age: Second, reach: Metre) -> Outcome {
    let moon = Kilogram(ratio * planet.mass.0);
    let rate_at = |axis: Metre| (total - planet.orbital(moon, axis)) / planet.inertia;
    let birth = planet.birth_axis();
    if rate_at(birth) <= planet.mean_motion(birth) {
        return Outcome::Fell {
            rate: total / planet.inertia,
        };
    }
    let migrated = migrated_axis(
        birth,
        ROCKY_K2_OVER_Q,
        moon,
        planet.mass,
        planet.radius,
        age,
    );
    let corotation = corotation_axis(total, planet.inertia, moon, planet.mass)
        .filter(|corotating| corotating.0 < migrated.0);
    let axis = corotation.unwrap_or(migrated);
    if axis.0 > reach.0 {
        return Outcome::Escaped {
            rate: rate_at(reach),
        };
    }
    match corotation {
        Some(axis) => Outcome::Corotating {
            rate: planet.mean_motion(axis),
            axis,
        },
        None => Outcome::Free {
            rate: rate_at(axis),
            axis,
        },
    }
}

/// The spin the impact moon leaves, and the moon, for a planet
/// (`trial.heliocentric` None), from [`draw`] on its formed `body`:
///
/// - no impact moon: `star_braked`, unchanged;
/// - a planet the star despun (`star_braked.state` not `Free`): the moon is
///   kept when no heavier than `max_moon_mass` (rocky `k2/Q`, the age), the
///   spin stays `star_braked`;
/// - otherwise [`evolve`]: the moon fell (`system.moons.impact-fell`) or
///   escaped (`system.moons.impact-escaped`), the planet `Free` at the rate
///   it was left; or it is kept, `Free`, or `Corotating { moon: 1 }` (the
///   planet's only moon in 2b-1) at the moon's period.
///
/// The reach is [`PROGRADE_STABLE_HILL_FRACTION`] of the Hill radius on the
/// planet's orbit round the star. The state derives from the draws, the
/// body, the orbit, the host and the age; the period from the state and
/// the same nodes. The obliquity is the primordial one.
///
/// # Errors
///
/// The trace's.
pub(crate) fn braked_by_moon(
    star_braked: Spin,
    primordial: &RockySpin,
    body: &Body<'_>,
    trial: &Trial,
    trace: &mut Trace,
) -> Result<(Spin, Option<ImpactMoon>), SystemError> {
    let Some(drawn) = draw(trial.seed, body.radius) else {
        return Ok((star_braked, None));
    };
    let mass = Kilogram::from(*body.mass.value());
    let planet = Planet {
        mass,
        radius: Metre::from(body.radius),
        inertia: body.moment_of_inertia * mass.0 * Metre::from(body.radius).0.powi(2),
        density: body.density,
    };
    let moon = Kilogram(drawn.ratio * mass.0);
    let moon_at = |axis: Metre| ImpactMoon {
        mass: EarthMass::from(moon),
        axis: AstronomicalUnit::from(axis),
    };
    let age = Second::from(Year::from(*trial.age.value()));
    let star = Kilogram::from(*trial.host_mass.value());
    let axis = Metre::from(*trial.orbit.semi_major_axis.value());
    if *star_braked.state.value() != SpinState::Free {
        // A simplification: the kept moon stays at its birth orbit, the
        // star's tides having taken the spin it would have migrated on.
        let bound = max_moon_mass(star, mass, planet.radius, axis, ROCKY_K2_OVER_Q, age);
        let kept = (moon.0 <= bound.0).then(|| moon_at(planet.birth_axis()));
        return Ok((star_braked, kept));
    }
    let eccentricity = trial.orbit.eccentricity.value().get();
    let reach =
        Metre(PROGRADE_STABLE_HILL_FRACTION * hill_radius(axis, eccentricity, mass, star).0);
    let outcome = evolve(
        drawn.ratio,
        planet.momentum(drawn.momentum),
        planet,
        age,
        reach,
    );

    let mut from = vec![
        body.mass.node(),
        trial.age.node(),
        trial.host_mass.node(),
        trial.orbit.semi_major_axis.node(),
        trial.orbit.eccentricity.node(),
        star_braked.state.node(),
    ];
    from.extend(&body.from);
    for (code, value) in [
        (codes::ODDS_DRAW, drawn.odds),
        (codes::MASSIVE_DRAW, drawn.massive),
        (codes::MASS_RATIO, drawn.ratio),
        (codes::MOMENTUM_DRAW, drawn.momentum),
    ] {
        let fraction = Fraction::new(value).expect("a draw of the impact stream is a fraction");
        from.push(
            trace
                .leaf(Code::of(code), fraction, Provenance::Drawn)?
                .node(),
        );
    }
    let (code, state, rate, kept) = match outcome {
        Outcome::Fell { rate } => (codes::FELL, SpinState::Free, rate, None),
        Outcome::Escaped { rate } => (codes::ESCAPED, SpinState::Free, rate, None),
        Outcome::Free { rate, axis } => (codes::SPIN_STATE, SpinState::Free, rate, Some(axis)),
        Outcome::Corotating { rate, axis } => (
            codes::SPIN_STATE,
            SpinState::Corotating { moon: 1 },
            rate,
            Some(axis),
        ),
    };
    let state = trace.record(Code::of(code), state, &from)?;
    let mut period_from = vec![state.node()];
    period_from.extend(from);
    let rotation_period = trace.record(
        Code::of(codes::PERIOD),
        Day(TAU / rate / DAY.0),
        &period_from,
    )?;
    let spin = Spin {
        rotation_period,
        obliquity: primordial.obliquity,
        state,
    };
    Ok((spin, kept.map(moon_at)))
}

#[cfg(test)]
#[path = "impact_tests.rs"]
mod tests;
