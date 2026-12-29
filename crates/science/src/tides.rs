//! The spin a host's tides leave a body: the constant-phase-lag (CPL)
//! despinning of Barnes 2017, integrated in closed form, the
//! pseudo-synchronous rate a fluid body settles at (Leconte et al. 2010,
//! after Hut 1981), and the Roche-model break-up bound of a centrally
//! condensed body. See `docs/science/tidal-locking.md`. Also the heaviest
//! moon a planet's tides leave it over an age (Barnes & O'Brien 2002),
//! see `docs/science/how-many-moons.md`.

use crate::constants::GRAVITATIONAL_CONSTANT;
use crate::units::{Kilogram, Metre, Radian, Second, Watt};
use std::f64::consts::TAU;

/// Definition: the spin, as a multiple of the mean motion `n`, at which
/// the despinning stops: `Ω = 1.5 n`. Below it the CPL law of Barnes 2017
/// has a known pathology (its bracket `4 − 68 e²` vanishes near
/// `e ≈ 0.24`), so a body that reaches it within its age is despun, its
/// end state decided by the caller (a domain limit of [`spin_down`]).
pub const DESPUN_SPIN_RATIO: f64 = 1.5;

/// Definition: the largest spin of a centrally condensed (Roche-model)
/// body as a fraction of `sqrt(GM / R³)`, `R` the polar (about unspun)
/// radius: `sqrt(8/27)`. With all the mass at the centre, the potential is
/// `−GM/r − ½ Ω² r² sin²θ`; at break-up `GM/R_e² = Ω² R_e`, and the pole
/// and the equator on one equipotential give `GM/R_p = 1.5 GM/R_e`, so
/// `R_e = 1.5 R_p` and `Ω² R_p³ / GM = 1/1.5³ = 8/27` (derived, study E1
/// Q5). Above it the equator sheds mass.
pub const ROCHE_BREAK_UP_FRACTION: f64 = 0.544_331_053_951_817_4;

/// Source: Jupiter's moment of inertia factor `C / (M R²)`, 0.254 (NASA
/// NSSDCA Jupiter fact sheet, row "Moment of inertia (I/MR²)").
pub const JUPITER_MOMENT_OF_INERTIA: f64 = 0.254;

/// Source: the outermost stable prograde moon orbit as a share of the
/// planet's Hill radius, `f = 0.36` (Barnes & O'Brien 2002, ApJ 575,
/// 1087, eq 6), the orbit [`max_moon_mass`] lets a moon migrate out to.
pub const PROGRADE_STABLE_HILL_FRACTION: f64 = 0.36;

/// The heaviest moon a planet's tides leave it at `age`: a heavier moon
/// spirals out past [`PROGRADE_STABLE_HILL_FRACTION`] of the Hill radius
/// and is lost, or (round a planet the star despun) in. Barnes & O'Brien
/// 2002 (ApJ 575, 1087; arXiv:astro-ph/0205035) eq 8:
///
/// `M_max = (2/13) [(f a_p)³ / (3 M_*)]^(13/6) M_p^(8/3) Q_p / (3 k2_p T R_p⁵ √G)`
///
/// with `star` the star's mass `M_*`, `planet` and `radius` the planet's
/// `M_p` and `R_p`, `axis` its heliocentric semi-major axis `a_p`,
/// `k2_over_q` its `k2_p / Q_p` and `age` the time `T`.
pub fn max_moon_mass(
    star: Kilogram,
    planet: Kilogram,
    radius: Metre,
    axis: Metre,
    k2_over_q: f64,
    age: Second,
) -> Kilogram {
    let stable = (PROGRADE_STABLE_HILL_FRACTION * axis.0).powi(3) / (3.0 * star.0);
    // Source: Barnes & O'Brien 2002 eq 8's coefficient 2/13 and powers
    // 13/6 and 8/3.
    Kilogram(
        2.0 / 13.0 * stable.powf(13.0 / 6.0) * planet.0.powf(8.0 / 3.0)
            / (3.0 * k2_over_q * age.0 * radius.0.powi(5) * GRAVITATIONAL_CONSTANT.sqrt()),
    )
}

/// The time in which the tides a `host` raises on a synchronous body of
/// `mass`, `radius` and `k2_over_q`, on an orbit of semi-major axis
/// `axis`, divide its eccentricity by e: `(4/63) Q' (m/M) (a/R)^5 / n`
/// with `Q' = 3 Q / (2 k2)`, so `(2/21) (Q/k2) (m/M) (a/R)^5 / n`.
///
/// Source: Goldreich & Soter 1966 (Icarus 5, 375), as written by Jackson,
/// Greenberg & Barnes 2008 (ApJ 678, 1396, eq. 4, the planetary term; read
/// in arXiv:0801.0716). It is the time [`crate::heat::tidal`] takes to
/// radiate `e² G M m / a`: one tide, one `k2/Q`.
pub fn circularisation_time(
    host: Kilogram,
    mass: Kilogram,
    radius: Metre,
    axis: Metre,
    k2_over_q: f64,
) -> Second {
    let n = (GRAVITATIONAL_CONSTANT * host.0 / axis.0.powi(3)).sqrt();
    // Source: Jackson et al. 2008 eq. 4's coefficient 4/63 on Q' = 3 Q / (2
    // k2), 2/21 on Q/k2, and its power 5.
    Second(2.0 / 21.0 / k2_over_q * (mass.0 / host.0) * (axis.0 / radius.0).powi(5) / n)
}

/// The eccentricity left after `age` of the `drawn` one, damped in the
/// `circularisation` time towards the one a resonance forces (`forced`, 0
/// without a resonance): the heat goes as `e²`, so `e² - forced²` decays
/// as `exp(-2 t / τ)`. Never under `forced`: a resonance holds it there
/// whatever the age, as its heat is held at its equilibrium.
pub fn damped_eccentricity(drawn: f64, forced: f64, circularisation: Second, age: Second) -> f64 {
    let free = (drawn * drawn - forced * forced).max(0.0);
    (forced * forced + free * (-2.0 * age.0 / circularisation.0).exp()).sqrt()
}

/// The orbit a moon of mass `moon` has migrated out to after `time` from
/// `start`, round a planet of mass `planet` and `radius` with `k2_over_q`
/// (constant-Q tides, Goldreich 1966; Murray & Dermott 1999 §4.9):
/// `a^(13/2) = a0^(13/2) + (39/2) (k2/Q) (m/M) √(GM) R⁵ t`.
pub fn migrated_axis(
    start: Metre,
    k2_over_q: f64,
    moon: Kilogram,
    planet: Kilogram,
    radius: Metre,
    time: Second,
) -> Metre {
    // Source: the coefficient 39/2 and power 13/2 of the same law.
    let grown = 39.0 / 2.0
        * k2_over_q
        * (moon.0 / planet.0)
        * (GRAVITATIONAL_CONSTANT * planet.0).sqrt()
        * radius.0.powi(5)
        * time.0;
    // Source: a^(13/2) grows linearly in time (Murray & Dermott 1999, §4.9).
    Metre((start.0.powf(6.5) + grown).powf(1.0 / 6.5))
}

/// A moon of a resonant chain: its mass, orbit and period.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbiter {
    pub mass: Kilogram,
    pub semi_major_axis: Metre,
    pub period: Second,
}

impl Orbiter {
    /// The mean motion `n = 2 pi / P`, rad/s.
    fn mean_motion(&self) -> f64 {
        TAU / self.period.0
    }

    /// The orbital angular momentum `L = m n a^2`, kg m^2/s.
    fn angular_momentum(&self) -> f64 {
        self.mass.0 * self.mean_motion() * self.semi_major_axis.0.powi(2)
    }
}

/// The torque (N m) the tide `moon` raises on a host of `host_radius` and
/// `host_k2_over_q` exerts back on its orbit: `T = 3/2 (k2/Q) G m^2 R^5 / a^6`
/// (Murray & Dermott 1999, eq 4.161, the form Meyer & Wisdom 2007 use).
fn torque(host_radius: Metre, host_k2_over_q: f64, moon: &Orbiter) -> f64 {
    // Source: the coefficient 3/2 of the same law.
    1.5 * host_k2_over_q * GRAVITATIONAL_CONSTANT * moon.mass.0.powi(2) * host_radius.0.powi(5)
        / moon.semi_major_axis.0.powi(6)
}

/// The equilibrium tidal heat of two moons locked in a resonance round a
/// host of `host_radius` and `host_k2_over_q` (energy and angular momentum
/// balance, Meyer & Wisdom 2007, Icarus 188, 535, eq 15: the inner moon's
/// torque alone; their eq 17 adds the outer moon's and halves Enceladus's
/// heat). The host's torque `T` on the inner moon feeds the orbits the
/// energy `n_0 T`; locked together the pair migrates as one at
/// `n_bar = sum n_i L_i / sum L_i` (`L = m n a^2`) and its orbits take
/// `n_bar T`; the rest, `T (n_0 - n_bar)`, is dissipated by the
/// eccentricity the resonance forces.
///
/// Source: the host raises no torque on the outer moon. Nimmo, Neveu &
/// Howett 2023 (Space Sci. Rev. 219, 57, sect. 3.1) find a torque on both
/// moons unlikely in theory, but astrometry finds one on Dione (Jacobson
/// 2022 measures it), and their best guess is a small torque on Dione and
/// about 50 GW. Fuller et al. 2016 (sect. 5.4) find about 50 GW for
/// Enceladus when the outer moon does not migrate.
///
/// Departure: the locked k2/Q stays fitted on the inner moon alone
/// ([`locked_k2_over_q`]), not on the pair's joint migration. With no
/// torque on Dione and k2/Q fitted on the pair, Nimmo 2023 (Table 1) find
/// 130 to 350 GW, beyond the 54 GW bound of Miles et al. 2025; with both
/// torques they find 7 GW.
pub fn pair_heat(host_radius: Metre, host_k2_over_q: f64, inner: Orbiter, outer: Orbiter) -> Watt {
    let torque = torque(host_radius, host_k2_over_q, &inner);
    let momentum = inner.angular_momentum() + outer.angular_momentum();
    let mean_n = (inner.mean_motion() * inner.angular_momentum()
        + outer.mean_motion() * outer.angular_momentum())
        / momentum;
    Watt(torque * (inner.mean_motion() - mean_n))
}

/// The `k2/Q` of a host under resonance locking: it dissipates so that
/// `inner`, the inner moon of a chain, migrates out on `a / (da/dt) =
/// migration` (Fuller, Luan & Quataert 2016, MNRAS 458, 3867). Its orbital
/// angular momentum `L = m sqrt(G M a)` grows at the torque `T`, so
/// `da/a = 2T/L` and `k2/Q = m sqrt(G M a) / (2 t) / T(k2/Q = 1)`. Not
/// capped: the cap is the caller's.
pub fn locked_k2_over_q(
    host: Kilogram,
    host_radius: Metre,
    inner: Orbiter,
    migration: Second,
) -> f64 {
    let momentum =
        inner.mass.0 * (GRAVITATIONAL_CONSTANT * host.0 * inner.semi_major_axis.0).sqrt();
    momentum / (2.0 * migration.0) / torque(host_radius, 1.0, &inner)
}

/// The outer orbit where the planet's spin equals the moon's mean motion,
/// where an outward-migrating moon stops. The planet holds the angular
/// momentum `total` (kg m² s⁻¹, the system's `L`) with the moon's orbital
/// share `m √(G M a)` (`M` the planet's mass alone), so its spin is
/// `ω_p = (L - m √(G M a)) / C` with `inertia` `C`, and `n = √(G M / a³)`.
/// Returns the largest `a` with `ω_p = n`, or `None` when `ω_p < n`
/// everywhere (no real root). `ω_p - n` is negative at small `a` and again
/// from `a_L = (L / m)² / (G M)` outwards, where the moon alone holds `L`,
/// so the outer root lies below `a_L`: walk down from it to the first
/// positive point, then bisect.
pub fn corotation_axis(
    total: f64,
    inertia: f64,
    moon: Kilogram,
    planet: Kilogram,
) -> Option<Metre> {
    let gm = GRAVITATIONAL_CONSTANT * planet.0;
    let excess = |a: f64| (total - moon.0 * (gm * a).sqrt()) / inertia - (gm / a.powi(3)).sqrt();
    let mut high = (total / moon.0).powi(2) / gm;
    // shortcut: 0.9 steps may jump a very narrow positive window, widen if the
    // spin never exceeds the mean motion by more than a sliver.
    let mut low = high;
    for _ in 0..400 {
        // Definition: the search step down from a_L, not a physical value.
        low *= 0.9;
        if excess(low) >= 0.0 {
            for _ in 0..200 {
                let mid = 0.5 * (low + high);
                if excess(mid) >= 0.0 {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            return Some(Metre(low));
        }
        high = low;
    }
    None
}

/// A body raising and feeling its host's tide on its orbit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tide {
    /// The host's mass, `M_j` in Barnes 2017.
    pub host: Kilogram,
    /// The body's mass, `M_i`.
    pub mass: Kilogram,
    /// The body's radius, `R_i`.
    pub radius: Metre,
    /// The body's moment of inertia factor `C / (M R²)`, `r_g²`.
    pub moment_of_inertia: f64,
    /// The body's `k2 / Q`.
    pub k2_over_q: f64,
    pub semi_major_axis: Metre,
    pub eccentricity: f64,
    /// The angle between the spin axis and the orbit normal, `ψ`.
    pub obliquity: Radian,
}

impl Tide {
    /// The mean motion `n = sqrt(G (M_i + M_j) / a³)`, rad/s.
    pub fn mean_motion(&self) -> f64 {
        (GRAVITATIONAL_CONSTANT * (self.host.0 + self.mass.0) / self.semi_major_axis.0.powi(3))
            .sqrt()
    }

    /// The rate of change of the spin `Ω` (rad/s), rad/s²: Barnes 2017
    /// (CeMDA 129, 509; arXiv:1708.02981), the spin line of the block
    /// numbered (1)–(2), p7, with `Z′` of eq 3 and the signs of eq 5:
    ///
    /// ```text
    /// dΩ/dt = −Z′ / (8 M r_g² R² n) · (4ε0 + e² [−20ε0 + 49ε1 + ε2]
    ///                                  + 2 sin²ψ [−2ε0 + ε8 + ε9])
    /// Z′ = 3 G² k2 M_j² (M_i + M_j) R⁵ / (a⁹ n Q)
    /// ε0 = σ(2Ω − 2n), ε1 = σ(2Ω − 3n), ε2 = σ(2Ω − n),
    /// ε8 = σ(Ω − 2n), ε9 = σ(Ω), σ the sign (0 at 0).
    /// ```
    pub fn spin_rate(&self, spin: f64) -> f64 {
        let g = GRAVITATIONAL_CONSTANT;
        let n = self.mean_motion();
        let (m, mh, r, a) = (
            self.mass.0,
            self.host.0,
            self.radius.0,
            self.semi_major_axis.0,
        );
        let z = 3.0 * g * g * self.k2_over_q * mh * mh * (m + mh) * r.powi(5) / (a.powi(9) * n);
        let sign = |x: f64| {
            if x > 0.0 {
                1.0
            } else if x < 0.0 {
                -1.0
            } else {
                0.0
            }
        };
        let e0 = sign(2.0 * spin - 2.0 * n);
        let e1 = sign(2.0 * spin - 3.0 * n);
        let e2 = sign(2.0 * spin - n);
        let e8 = sign(spin - 2.0 * n);
        let e9 = sign(spin);
        let e_sq = self.eccentricity * self.eccentricity;
        let sin_sq = self.obliquity.0.sin().powi(2);
        // Source: Barnes 2017 eq 1–2, the integers of the bracket.
        let bracket =
            4.0 * e0 + e_sq * (-20.0 * e0 + 49.0 * e1 + e2) + 2.0 * sin_sq * (-2.0 * e0 + e8 + e9);
        // Definition: 8, the denominator of Barnes 2017's spin line.
        -z / (8.0 * m * self.moment_of_inertia * r * r * n) * bracket
    }
}

/// Where the despinning leaves a body at its age.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpinDown {
    /// Still above [`DESPUN_SPIN_RATIO`] `n`: the rotation period.
    Spinning(Second),
    /// Despun to [`DESPUN_SPIN_RATIO`] `n` within the age, or born at or
    /// below it.
    Despun,
}

/// The spin `tide` leaves at `age` a body born with the rotation period
/// `initial`. Between the sign flips of [`Tide::spin_rate`] the rate is
/// constant, so the spin falls linearly: the law is integrated in closed
/// form, segment by segment (`Ω > 2n`, then `1.5n < Ω ≤ 2n`), each
/// segment's rate read at its middle. The integration stops at
/// [`DESPUN_SPIN_RATIO`] `n` (a domain limit); a body born at or below it
/// is despun from the start. A segment whose rate does not slow the spin
/// (`ψ = 90°` on a circular orbit) keeps it.
pub fn spin_down(tide: &Tide, initial: Second, age: Second) -> SpinDown {
    let n = tide.mean_motion();
    let floor = DESPUN_SPIN_RATIO * n;
    let mut spin = TAU / initial.0;
    let mut left = age.0;
    while spin > floor {
        let lower = if spin > 2.0 * n { 2.0 * n } else { floor };
        let rate = -tide.spin_rate((spin + lower) / 2.0);
        if rate <= 0.0 || (spin - lower) / rate > left {
            return SpinDown::Spinning(Second(TAU / (spin - rate.max(0.0) * left)));
        }
        left -= (spin - lower) / rate;
        spin = lower;
    }
    SpinDown::Despun
}

/// The pseudo-synchronous spin of a fluid body over its mean motion,
/// `N(e) / Ω(e)`: Leconte et al. 2010 (A&A 516, A64; arXiv:1004.0463)
/// eq 12 at zero obliquity, with `N(e)` of eq 3 and `Ω(e)` of eq 11, after
/// Hut 1981 (A&A 99, 126, eq 42, cited through Leconte et al.). About
/// `1 + 6 e²` at small `e` (Leconte et al. p5).
pub fn pseudo_synchronous_ratio(eccentricity: f64) -> f64 {
    let e2 = eccentricity * eccentricity;
    let (e4, e6) = (e2 * e2, e2 * e2 * e2);
    let beta = 1.0 - e2;
    // Source: Leconte et al. 2010 eq 3, N(e)'s coefficients 15/2, 45/8,
    // 5/16 and power 6.
    let big_n = (1.0 + 7.5 * e2 + 5.625 * e4 + 0.3125 * e6) / beta.powi(6);
    // Source: Leconte et al. 2010 eq 11, Ω(e)'s coefficients 3, 3/8 and
    // power 9/2.
    let big_omega = (1.0 + 3.0 * e2 + 0.375 * e4) / beta.powf(4.5);
    big_n / big_omega
}

#[cfg(test)]
#[path = "tides_tests.rs"]
mod tests;
