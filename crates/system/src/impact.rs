//! The giant-impact moon of a rocky planet and the spin it leaves (#1297,
//! fixes #953): the moon is drawn on `trial.seed.derive("moons/impact")`,
//! born just outside the Roche limit, migrated out by the planet's
//! constant-Q tides over the system's age, and the planet's spin braked
//! by conserving the system's angular momentum; the star's tides then
//! brake the spin the moon left.
//!
//! The two tides act one after the other, not together: a sequential
//! approximation (the star's share is at most 0.65 % of the spin at 1 au,
//! study E1). The obliquity stays the primordial draw's.

use crate::archetype;
use crate::random::{log_uniform, uniform};
use crate::spin::{self, RockySpin, ramp};
use crate::{SystemError, Trial};
use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use science::constants::{DAY, GRAVITATIONAL_CONSTANT};
use science::heat::{ROCKY_K2_OVER_Q, TidalKind};
use science::orbit::{self, Rigidity, hill_radius, roche_limit};
use science::tides::{
    PROGRADE_STABLE_HILL_FRACTION, corotation_axis, max_moon_mass, migrated_axis,
};
use science::units::{
    AstronomicalUnit, Day, EarthMass, EarthRadius, Fraction, Kilogram, KilogramPerCubicMetre,
    Metre, Second, SolarMass, Year,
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
    /// The uniform the planet's post-impact spin is drawn with.
    pub(crate) const SPIN_DRAW: &str = "system.moons.impact-spin-draw";
    /// The spin state the impact moon leaves, the moon kept.
    pub(crate) const SPIN_STATE: &str = "system.moons.impact-spin-state";
    /// The spin state of a planet whose impact moon spiralled in.
    pub(crate) const FELL: &str = "system.moons.impact-fell";
    /// The spin state of a planet whose impact moon escaped past the reach.
    pub(crate) const ESCAPED: &str = "system.moons.impact-escaped";
    /// The rotation period at break-up, the fastest birth spin of a planet
    /// asked with its own day.
    pub(crate) const BREAK_UP_PERIOD: &str = "system.tide.break-up-period";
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

/// Calibration: the largest mass ratio of a massive moon, by planet
/// radius, a linear ramp decided by the user 2026-12-13 (#1297), as
/// legacy's SMALL_WORLD/LARGE_WORLD, between sourced ends: 0.06 from
/// 0.4 R⊕ (Source: Elser et al. 2011's cut; Barr & Bruck Syal 2017, MNRAS
/// 466, 4868), 0.15 below 0.25 R⊕ (Source: Charon, Canup 2005, Science
/// 307, 546). `(radius in R⊕, ratio)` knots.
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

/// Calibration: the planet's spin right after the impact, as a share of its
/// critical spin `ω_cr = √(GM/R³)`, drawn uniform. Derived: the 1.0-1.1 L_EM of the
/// Earth-Moon system (Canup 2008 via Elser et al. 2011; Ćuk et al. 2016;
/// Meier et al. 2024; Rufu & Canup 2020) with the Moon at 1.3 a_R gives the
/// Earth 0.279-0.316 ω_cr right after the impact; the calibration is the
/// same share of the critical spin for every planet (user, 2026-12-13, #1297).
const SPIN_OVER_CRITICAL: (f64, f64) = (0.279, 0.316);

/// The impact moon a planet keeps, round it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ImpactMoon {
    pub mass: EarthMass,
    pub axis: AstronomicalUnit,
    /// The node its mass derives from (the drawn mass ratio).
    pub mass_from: NodeId,
    /// The node its axis derives from (the spin state it was left with).
    pub axis_from: NodeId,
}

/// The formed planet whose impact moon is drawn.
pub(crate) struct Body<'a> {
    pub mass: &'a Traced<EarthMass>,
    pub radius: EarthRadius,
    /// Its moment of inertia factor `C / (M R²)`.
    pub moment_of_inertia: f64,
    /// Its bulk density, for the moon's Roche limit.
    pub density: KilogramPerCubicMetre,
    /// Its tidal response to the star.
    pub kind: TidalKind,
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
    spin: f64,
}

/// The impact draw of a planet of `radius` from `seed.derive("moons/impact")`:
/// the odds ([`IMPACT_MOON_ODDS`] × [`ODDS_RADIUS_RAMP`]), then massive or
/// light ([`MASSIVE_ODDS`]), the mass ratio log-uniform on its range, then
/// the post-impact spin's uniform. Always drawn in that order, so that the planet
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
    let spin = uniform(&mut rng);
    (odds < IMPACT_MOON_ODDS * ramp(&ODDS_RADIUS_RAMP, radius.0)).then_some(Draw {
        odds,
        massive,
        ratio,
        spin,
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

    /// The angular momentum the impact leaves for a spin uniform `u` and a
    /// moon of mass ratio `ratio` at its birth orbit: `C ω0 + m √(G M a0)`,
    /// `ω0` on [`SPIN_OVER_CRITICAL`] × `ω_cr`.
    fn momentum(self, u: f64, ratio: f64) -> f64 {
        let critical = (GRAVITATIONAL_CONSTANT * self.mass.0 / self.radius.0.powi(3)).sqrt();
        let share = SPIN_OVER_CRITICAL.0 + (SPIN_OVER_CRITICAL.1 - SPIN_OVER_CRITICAL.0) * u;
        let moon = Kilogram(ratio * self.mass.0);
        self.inertia * share * critical + self.orbital(moon, self.birth_axis())
    }

    /// The angular momentum of the planet turning at `rate` with a moon of
    /// mass ratio `ratio` born at its birth orbit and migrated over `age`;
    /// `None` when no birth spin below break-up leaves that rate.
    fn momentum_now(self, rate: f64, ratio: f64, age: Second) -> Option<f64> {
        let moon = Kilogram(ratio * self.mass.0);
        let birth = self.birth_axis();
        let total = self.inertia * rate + self.orbital(moon, self.migrated(moon, age));
        let born = (total - self.orbital(moon, birth)) / self.inertia;
        (born < self.mean_motion(self.radius)).then_some(total)
    }

    /// The orbit a moon of `moon` born at its birth orbit migrates to over
    /// `age` (`migrated_axis`, rocky `k2/Q`).
    fn migrated(self, moon: Kilogram, age: Second) -> Metre {
        migrated_axis(
            self.birth_axis(),
            ROCKY_K2_OVER_Q,
            moon,
            self.mass,
            self.radius,
            age,
        )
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
    /// planet's when the moon crossed it, or right after the impact when
    /// it was born past the reach.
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
    if birth.0 >= reach.0 {
        // Born past the reach (a planet very close to a small star): lost
        // at once, the spin the impact left.
        return Outcome::Escaped {
            rate: rate_at(birth),
        };
    }
    let migrated = planet.migrated(moon, age);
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

/// The spin a planet (`trial.heliocentric` None) is left with, and its
/// impact moon, from [`draw`] on its formed `body`:
///
/// - no impact moon: the star's tides on `primordial` ([`spin::tidal`]);
/// - otherwise the planet spins at `ω0` ([`SPIN_OVER_CRITICAL`]) right
///   after the impact and [`evolve`] gives the spin the moon leaves: the
///   moon fell (`system.moons.impact-fell`) or escaped
///   (`system.moons.impact-escaped`), the planet `Free`; or it is kept,
///   `Free`, or `Corotating { moon: 1 }` at the moon's period,
///   `orbit::period` with the planet as the host, as
///   [`crate::moons::of_rocky`] gives it (which renumbers the state once
///   the planet's moons are numbered closest first);
/// - then the star's tides brake that spin ([`spin::tidal`], its period as
///   the primordial one). When they despin or capture the planet (not
///   `Free`), the spin is theirs and the moon is kept at its birth orbit
///   when no heavier than `max_moon_mass` (rocky `k2/Q`, the age); else
///   the spin is the star's `Free` one, or the corotating one unchanged.
///
/// An archetype's asked day ([`crate::ArchetypePlacement::rotation_period`],
/// `primordial`'s period then) is the day the planet has now, so no tide
/// brakes it again (#1533). It holds when a planet born at break-up still
/// turns at least that fast under the star's tides: a slower birth then
/// left it. Otherwise the star's tides win, and the planet follows the
/// rules above from break-up or its drawn moon's spin. Under an asked day the
/// drawn moon is kept only when it can have left that day
/// ([`Planet::momentum_now`] and [`evolve`]): born below break-up, faster
/// than the moon's birth orbit, and still migrating within the reach.
///
/// The reach is [`PROGRADE_STABLE_HILL_FRACTION`] of the Hill radius on the
/// planet's orbit round the star. The mass ratio derives from the massive
/// draw and the body; the moon's state from the draws, the body, the
/// orbit, the host and the age; its period from the state and the same
/// nodes. The obliquity is the primordial one.
///
/// # Errors
///
/// The trace's.
pub(crate) fn braked_by_moon(
    primordial: RockySpin,
    body: &Body<'_>,
    trial: &Trial,
    trace: &mut Trace,
) -> Result<(Spin, Option<ImpactMoon>), SystemError> {
    let tide = spin::Braked {
        mass: body.mass,
        radius: body.radius,
        moment_of_inertia: Some(body.moment_of_inertia),
        kind: body.kind,
        from: body.from.clone(),
    };
    let mass = Kilogram::from(*body.mass.value());
    let planet = Planet {
        mass,
        radius: Metre::from(body.radius),
        inertia: body.moment_of_inertia * mass.0 * Metre::from(body.radius).0.powi(2),
        density: body.density,
    };
    let has_own_day = trial
        .archetype
        .as_ref()
        .and_then(archetype::placement)
        .is_some_and(|placed| placed.rotation_period.is_some());
    // The spin of the asked day, when the star's tides let it be.
    let mut asked = None;
    let mut primordial = primordial;
    if has_own_day {
        let day = primordial.rotation_period;
        let mut from = vec![body.mass.node()];
        from.extend(&body.from);
        let fastest = Day(TAU / planet.mean_motion(planet.radius) / DAY.0);
        primordial.rotation_period =
            trace.record(Code::of(codes::BREAK_UP_PERIOD), fastest, &from)?;
        let left = spin::tidal(primordial, &tide, trial, trace)?;
        if *left.state.value() == SpinState::Free && left.rotation_period.value().0 <= day.value().0
        {
            asked = Some(Spin {
                rotation_period: day,
                ..left
            });
        }
    }
    let Some(drawn) = draw(trial.seed, body.radius) else {
        let spin = match asked {
            Some(spin) => spin,
            None => spin::tidal(primordial, &tide, trial, trace)?,
        };
        return Ok((spin, None));
    };
    let age = Second::from(Year::from(*trial.age.value()));
    let star = Kilogram::from(*trial.host_mass.value());
    let axis = Metre::from(*trial.orbit.semi_major_axis.value());
    let eccentricity = trial.orbit.eccentricity.value().get();
    let reach =
        Metre(PROGRADE_STABLE_HILL_FRACTION * hill_radius(axis, eccentricity, mass, star).0);
    let outcome = if let Some(spin) = &asked {
        let day = Second::from(*spin.rotation_period.value());
        let outcome = planet
            .momentum_now(TAU / day.0, drawn.ratio, age)
            .map(|total| evolve(drawn.ratio, total, planet, age, reach));
        match outcome {
            Some(free @ Outcome::Free { .. }) => free,
            // No history of this moon leaves the asked day.
            _ => return Ok((spin.clone(), None)),
        }
    } else {
        let total = planet.momentum(drawn.spin, drawn.ratio);
        evolve(drawn.ratio, total, planet, age, reach)
    };

    let leaf = |trace: &mut Trace, code, value| {
        let fraction = Fraction::new(value).expect("a draw of the impact stream is a fraction");
        Ok::<_, SystemError>(
            trace
                .leaf(Code::of(code), fraction, Provenance::Drawn)?
                .node(),
        )
    };
    let odds = leaf(trace, codes::ODDS_DRAW, drawn.odds)?;
    let massive = leaf(trace, codes::MASSIVE_DRAW, drawn.massive)?;
    let spin_from = match &asked {
        Some(spin) => spin.rotation_period.node(),
        None => leaf(trace, codes::SPIN_DRAW, drawn.spin)?,
    };
    let mut ratio_from = vec![massive];
    ratio_from.extend(&body.from);
    let ratio = Fraction::new(drawn.ratio).expect("a mass ratio is a fraction");
    let ratio = trace
        .record(Code::of(codes::MASS_RATIO), ratio, &ratio_from)?
        .node();
    let mut from = vec![
        body.mass.node(),
        trial.age.node(),
        trial.host_mass.node(),
        trial.orbit.semi_major_axis.node(),
        trial.orbit.eccentricity.node(),
    ];
    from.extend(&body.from);
    from.extend([odds, massive, spin_from, ratio]);
    let (code, state, kept) = match outcome {
        Outcome::Fell { .. } => (codes::FELL, SpinState::Free, None),
        Outcome::Escaped { .. } => (codes::ESCAPED, SpinState::Free, None),
        Outcome::Free { axis, .. } => (codes::SPIN_STATE, SpinState::Free, Some(axis)),
        Outcome::Corotating { axis, .. } => (
            codes::SPIN_STATE,
            SpinState::Corotating { moon: 1 },
            Some(axis),
        ),
    };
    let period = match outcome {
        // The moon's own period, as `moons::of_rocky` records it.
        Outcome::Corotating { axis, .. } => {
            orbit::period(AstronomicalUnit::from(axis), SolarMass::from(planet.mass))
        }
        Outcome::Fell { rate } | Outcome::Escaped { rate } | Outcome::Free { rate, .. } => {
            Day(TAU / rate / DAY.0)
        }
    };
    let state = trace.record(Code::of(code), state, &from)?;
    let moon = Kilogram(drawn.ratio * mass.0);
    let moon_at = |axis: Metre, axis_from: NodeId| ImpactMoon {
        mass: EarthMass::from(moon),
        axis: AstronomicalUnit::from(axis),
        mass_from: ratio,
        axis_from,
    };
    if let Some(spin) = asked {
        return Ok((spin, kept.map(|axis| moon_at(axis, state.node()))));
    }
    let mut period_from = vec![state.node()];
    period_from.extend(from);
    let rotation_period = trace.record(Code::of(codes::PERIOD), period, &period_from)?;

    let moon_braked = RockySpin {
        rotation_period,
        obliquity: primordial.obliquity,
    };
    let star_braked = spin::tidal(moon_braked, &tide, trial, trace)?;
    if *star_braked.state.value() != SpinState::Free {
        // A simplification: the kept moon stays at its birth orbit, the
        // star's tides having taken the spin it would have migrated on.
        let bound = max_moon_mass(star, mass, planet.radius, axis, ROCKY_K2_OVER_Q, age);
        let kept = kept
            .filter(|_| moon.0 <= bound.0)
            .map(|_| moon_at(planet.birth_axis(), star_braked.state.node()));
        return Ok((star_braked, kept));
    }
    let kept = kept.map(|axis| moon_at(axis, state.node()));
    if matches!(outcome, Outcome::Corotating { .. }) {
        // The star does not lock it: the planet keeps turning with its moon.
        let spin = Spin {
            rotation_period,
            obliquity: primordial.obliquity,
            state,
        };
        return Ok((spin, kept));
    }
    Ok((star_braked, kept))
}

#[cfg(test)]
#[path = "impact_tests.rs"]
mod tests;
