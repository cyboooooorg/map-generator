//! The light at the top of the atmosphere by latitude: the daily mean at a
//! declination, its exact annual mean on a circular orbit, and the
//! equal-time season steps of an eccentric orbit.
//!
//! Insolations are relative to `S₀/4`, the global annual mean of a circular
//! orbit at the same semi-major axis; latitudes are read through
//! `x = sin φ`. The daily mean is Nadeau & McGehee 2021 (eq. 45–47), ported
//! from the tag `legacy-final` (`climate.rs`). The seasons follow Vladilo
//! et al. 2013 (ApJ 767, 65, appendix A.5, eq. A23–A29): flux
//! `∝ (a/r)²` (A23), `r/a = 1 − e cos E` (A24), declination
//! `sin δ = sin ε sin λ` with `λ = ν + λ_P` counted from the northern spring
//! equinox (A25–A26), the true anomaly (A27) and Kepler's equation (A28)
//! over a mean anomaly uniform in time (A29). Study 42 of the Wiki, § 7–8;
//! reader's page `docs/science/energy-balance-climate.md`.

use crate::units::{Fraction, Radian};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Daily-mean insolation at the top of the atmosphere at `latitude` when
/// the star stands over latitude `declination`, relative to the global
/// annual mean `S₀/4` of a circular orbit (Nadeau & McGehee 2021, eq.
/// 45–47, after Sellers 1965, doi:10.1016/j.jmaa.2021.125129):
///
/// `Q = (4/π) (h₀ sin φ sin δ + cos φ cos δ sin h₀)`, `cos h₀ = −tan φ tan δ`,
///
/// `h₀` the half-length of the day as an angle (0 in polar night, π in
/// polar day). The North Pole at the June solstice of Earth gets 1.59
/// (541 W/m²), the equator 1.17 (397 W/m²).
pub fn daily_insolation(latitude: Radian, declination: Radian) -> f64 {
    let (latitude, declination) = (latitude.0, declination.0);
    let x = -latitude.tan() * declination.tan();
    let h0 = if x >= 1.0 {
        0.0
    } else if x <= -1.0 {
        PI
    } else {
        x.acos()
    };
    let q = 4.0 / PI
        * (h0 * latitude.sin() * declination.sin() + latitude.cos() * declination.cos() * h0.sin());
    q.max(0.0)
}

/// Declination of the star at a true longitude `longitude` along the orbit
/// from the northern spring equinox, for an obliquity `obliquity`:
/// `sin δ = sin ε sin λ` (Nadeau & McGehee 2021; Vladilo et al. 2013
/// eq. A25).
pub fn declination(obliquity: Radian, longitude: Radian) -> Radian {
    Radian((obliquity.0.sin() * longitude.0.sin()).asin())
}

/// Definition: the convergence of Kepler's equation, radians: Newton's
/// step on the eccentric anomaly falls below it.
pub const KEPLER_TOLERANCE: f64 = 1e-12;

/// Definition: the most iterations of Kepler's equation; the safeguarded
/// Newton halves a bracket of width `2e` at worst, which reaches
/// [`KEPLER_TOLERANCE`] in 41.
const KEPLER_ITERATIONS: usize = 64;

/// The eccentric anomaly `E` of a mean anomaly `M`, the root of Kepler's
/// equation `E − e sin E = M` (Vladilo et al. 2013 eq. A28), by Newton's
/// method safeguarded by bisection within `[M − e, M + e]`. The function
/// is monotone, so the root is unique and continuous in `M`: a mean
/// anomaly past `2π` gives an eccentric one past `2π` too.
pub fn eccentric_anomaly(mean: Radian, e: Fraction) -> Radian {
    let (m, e) = (mean.0, e.get());
    // Not `bisect`: Newton steps, bisecting only when a step leaves the bracket.
    let (mut lo, mut hi) = (m - e, m + e);
    let mut big_e = m + e * m.sin();
    for _ in 0..KEPLER_ITERATIONS {
        let f = big_e - e * big_e.sin() - m;
        if f == 0.0 {
            break;
        }
        if f > 0.0 {
            hi = big_e;
        } else {
            lo = big_e;
        }
        let newton = big_e - f / (1.0 - e * big_e.cos());
        let next = if newton >= lo && newton <= hi {
            newton
        } else {
            0.5 * (lo + hi)
        };
        let step = (next - big_e).abs();
        big_e = next;
        if step < KEPLER_TOLERANCE {
            break;
        }
    }
    Radian(big_e)
}

/// The true anomaly `ν` of an eccentric anomaly `E`:
/// `tan(ν/2) = √((1 + e)/(1 − e)) tan(E/2)` (Vladilo et al. 2013 eq. A27),
/// on the same turn as `E`, so that it winds continuously with it.
pub fn true_anomaly(eccentric: Radian, e: Fraction) -> Radian {
    let e = e.get();
    let turns = (eccentric.0 / TAU).round();
    let half = 0.5 * (eccentric.0 - turns * TAU);
    let nu = 2.0 * ((1.0 + e).sqrt() * half.sin()).atan2((1.0 - e).sqrt() * half.cos());
    Radian(nu + turns * TAU)
}

/// The mean anomaly of a true anomaly: eq. A27 inverted, then A28.
fn mean_anomaly(true_anomaly: f64, e: Fraction) -> f64 {
    let e = e.get();
    let half = 0.5 * true_anomaly;
    let big_e = 2.0 * ((1.0 - e).sqrt() * half.sin()).atan2((1.0 + e).sqrt() * half.cos());
    big_e - e * big_e.sin()
}

/// The Legendre polynomial `Pₙ(x)`, by Bonnet's recurrence
/// `(k + 1) Pₖ₊₁ = (2k + 1) x Pₖ − k Pₖ₋₁`.
pub fn legendre(n: usize, x: f64) -> f64 {
    if n == 0 {
        return 1.0;
    }
    let (mut previous, mut current) = (1.0, x);
    for k in 1..n {
        let k = k as f64;
        let next = ((2.0 * k + 1.0) * x * current - k * previous) / (k + 1.0);
        previous = current;
        current = next;
    }
    current
}

/// `(1 − x²) P′ₙ(x)`, finite at the poles. Definition: the Legendre
/// identity `(1 − x²) P′ₙ = n (Pₙ₋₁ − x Pₙ)`, 0 for `n = 0`.
pub fn legendre_slope(n: usize, x: f64) -> f64 {
    if n == 0 {
        return 0.0;
    }
    n as f64 * (legendre(n - 1, x) - x * legendre(n, x))
}

/// `∫ Pₙ dx` from `from` to `to`, in closed form: `(Pₙ₊₁ − Pₙ₋₁)/(2n + 1)`
/// for `n ≥ 1` (the identity `(2n + 1) Pₙ = P′ₙ₊₁ − P′ₙ₋₁`), `to − from`
/// for `n = 0`.
pub fn legendre_integral(n: usize, from: f64, to: f64) -> f64 {
    if n == 0 {
        return to - from;
    }
    let antiderivative = |x: f64| (legendre(n + 1, x) - legendre(n - 1, x)) / (2 * n + 1) as f64;
    antiderivative(to) - antiderivative(from)
}

/// Definition: the positive abscissae of the 16-point Gauss–Legendre rule
/// on `[−1, 1]` (Abramowitz & Stegun 1964, Table 25.4, n = 16); the rule
/// is symmetric.
pub(crate) const GAUSS_NODES: [f64; 8] = [
    0.095_012_509_837_637_44,
    0.281_603_550_779_258_9,
    0.458_016_777_657_227_37,
    0.617_876_244_402_643_8,
    0.755_404_408_355_003,
    0.865_631_202_387_831_8,
    0.944_575_023_073_232_6,
    0.989_400_934_991_649_9,
];

/// Definition: the weights of [`GAUSS_NODES`] (Abramowitz & Stegun 1964,
/// Table 25.4, n = 16).
pub(crate) const GAUSS_WEIGHTS: [f64; 8] = [
    0.189_450_610_455_068_5,
    0.182_603_415_044_923_58,
    0.169_156_519_395_002_54,
    0.149_595_988_816_576_74,
    0.124_628_971_255_533_88,
    0.095_158_511_682_492_79,
    0.062_253_523_938_647_893,
    0.027_152_459_411_754_095,
];

/// The nodes and weights of [`integrate`] over one piece `[a, b]`: the
/// 16-point rule after the change of variable `t = a + (b − a)(3s² −
/// 2s³)`, `s` in `[0, 1]`, which smooths the square-root edges of the
/// insolation where a polar day starts or ends, at either end of a piece.
fn piece_nodes(a: f64, b: f64) -> impl Iterator<Item = (f64, f64)> {
    GAUSS_NODES
        .iter()
        .zip(GAUSS_WEIGHTS)
        .flat_map(move |(node, weight)| {
            [0.5 * (1.0 - node), 0.5 * (1.0 + node)].map(|s| {
                let t = a + (b - a) * s * s * (3.0 - 2.0 * s);
                // Definition: d/ds of the smoothstep s²(3 - 2s) is 6s(1 - s), the Jacobian of the map.
                (t, 0.5 * weight * (b - a) * 6.0 * s * (1.0 - s))
            })
        })
}

/// The pieces of `[low, high]` split at the `breaks` that fall inside.
fn pieces(low: f64, high: f64, breaks: &[f64]) -> Vec<(f64, f64)> {
    let mut points: Vec<f64> = breaks
        .iter()
        .copied()
        .filter(|x| *x > low && *x < high)
        .collect();
    points.sort_by(f64::total_cmp);
    points.insert(0, low);
    points.push(high);
    points.windows(2).map(|w| (w[0], w[1])).collect()
}

/// `∫ f` from `from` to `to`, split at the `breaks` that fall inside (the
/// polar circles), each piece by [`piece_nodes`].
pub(crate) fn integrate(f: impl Fn(f64) -> f64, from: f64, to: f64, breaks: &[f64]) -> f64 {
    let (low, high, sign) = if from <= to {
        (from, to, 1.0)
    } else {
        (to, from, -1.0)
    };
    sign * pieces(low, high, breaks)
        .into_iter()
        .flat_map(|(a, b)| piece_nodes(a, b))
        .map(|(t, weight)| weight * f(t))
        .sum::<f64>()
}

/// The exact annual mean of [`daily_insolation`] at `x = sin φ` over a
/// circular orbit: the year folded on its quarter, where
/// `δ(π − λ) = δ(λ)` and `δ(λ + π) = −δ(λ)`, split where the polar day
/// begins (`sin ε sin λ = cos φ`).
fn annual_mean(obliquity: Radian, x: f64) -> f64 {
    let latitude = Radian(x.clamp(-1.0, 1.0).asin());
    let (sin_tilt, cos_latitude) = (obliquity.0.sin(), latitude.0.cos());
    let breaks = if cos_latitude < sin_tilt {
        vec![(cos_latitude / sin_tilt).asin()]
    } else {
        Vec::new()
    };
    let quarter = integrate(
        |longitude| {
            let delta = declination(obliquity, Radian(longitude));
            0.5 * (daily_insolation(latitude, delta) + daily_insolation(latitude, Radian(-delta.0)))
        },
        0.0,
        FRAC_PI_2,
        &breaks,
    );
    quarter / FRAC_PI_2
}

/// Definition: the nodes of [`AnnualInsolation`]'s tables, equally spaced
/// in `x` from the equator to the pole (256 intervals).
const TABLE_NODES: usize = 257;

/// Definition: the Legendre modes [`AnnualInsolation::moment`] tabulates,
/// 0 to 6 (the modes of the annual and seasonal solves, plan of #796).
pub const MODES: usize = 7;

/// The exact annual mean insolation `S(x)` of a circular orbit, relative
/// to 1 (its global mean), at an obliquity, tabulated once per body. An
/// eccentric orbit multiplies every latitude by the same `1/√(1 − e²)`
/// (Vladilo et al. 2013 eq. 10). With no tilt the poles get nothing; at
/// Earth's tilt the equator gets 1.22 and the poles 0.51; from 53.9° the
/// poles get more than the equator (Nadeau & McGehee 2017,
/// doi:10.1016/j.icarus.2017.01.040).
///
/// `S` is even in `x`. The table holds `S` at [`TABLE_NODES`] nodes from
/// `x = 0` to 1 and, for each mode `n` below [`MODES`], the cumulative
/// moment `∫₀ˣ Pₙ S dx`, each interval integrated by [`integrate`]'s rule
/// with a break at the polar circle `x = cos ε`.
#[derive(Clone, Debug)]
pub struct AnnualInsolation {
    values: Vec<f64>,
    cumulative: Vec<[f64; MODES]>,
}

impl AnnualInsolation {
    /// The table at `obliquity`, in `[0, π/2]`.
    pub fn new(obliquity: Radian) -> Self {
        let values: Vec<f64> = (0..TABLE_NODES)
            .map(|j| annual_mean(obliquity, Self::node(j)))
            .collect();
        let circle = [obliquity.0.cos()];
        let mut cumulative = vec![[0.0; MODES]; TABLE_NODES];
        for j in 1..TABLE_NODES {
            let mut row = cumulative[j - 1];
            // One evaluation of `S` per quadrature node, shared by every
            // mode.
            for (a, b) in pieces(Self::node(j - 1), Self::node(j), &circle) {
                for (t, weight) in piece_nodes(a, b) {
                    let s = annual_mean(obliquity, t) * weight;
                    for (n, total) in row.iter_mut().enumerate() {
                        *total += legendre(n, t) * s;
                    }
                }
            }
            cumulative[j] = row;
        }
        Self { values, cumulative }
    }

    /// `S(x)`, linear between the nodes, for `x` in `[−1, 1]`.
    pub fn at(&self, x: f64) -> f64 {
        let (j, t) = Self::locate(x.abs());
        if t == 0.0 {
            return self.values[j];
        }
        self.values[j] * (1.0 - t) + self.values[j + 1] * t
    }

    /// `∫ Pₙ S dx` from `from` to `to`, both in `[−1, 1]`, for `n` below
    /// [`MODES`]: the cumulative table, exact at the nodes, cubic
    /// (Hermite, with the slopes `Pₙ S`) between them.
    pub fn moment(&self, n: usize, from: f64, to: f64) -> f64 {
        assert!(n < MODES, "mode {n} is not tabulated (0 to {})", MODES - 1);
        self.primitive(n, to) - self.primitive(n, from)
    }

    /// `x` of node `j`.
    fn node(j: usize) -> f64 {
        j as f64 / (TABLE_NODES - 1) as f64
    }

    /// `∫₀ˣ Pₙ S dx`; for `x < 0`, `−(−1)ⁿ` times its value at `|x|`.
    fn primitive(&self, n: usize, x: f64) -> f64 {
        let sign = match (x < 0.0, n.is_multiple_of(2)) {
            (false, _) => 1.0,
            (true, true) => -1.0,
            (true, false) => 1.0,
        };
        let (j, t) = Self::locate(x.abs());
        let value = if t == 0.0 {
            self.cumulative[j][n]
        } else {
            let h = Self::node(1);
            let slope = |i: usize| h * legendre(n, Self::node(i)) * self.values[i];
            let (t2, t3) = (t * t, t * t * t);
            self.cumulative[j][n] * (2.0 * t3 - 3.0 * t2 + 1.0)
                + slope(j) * (t3 - 2.0 * t2 + t)
                + self.cumulative[j + 1][n] * (3.0 * t2 - 2.0 * t3)
                + slope(j + 1) * (t3 - t2)
        };
        sign * value
    }

    /// The interval of `x` in `[0, 1]` and the position within it.
    fn locate(x: f64) -> (usize, f64) {
        let scaled = x.clamp(0.0, 1.0) * (TABLE_NODES - 1) as f64;
        let j = (scaled.floor() as usize).min(TABLE_NODES - 1);
        (j, scaled - j as f64)
    }
}

/// Definition: the season steps of a near-circular orbit, the calendar's
/// twelve months.
const BASE_STEPS: usize = 12;

/// Definition: the most doublings of [`BASE_STEPS`], which caps the steps
/// at [`MAX_STEPS`].
const MAX_DOUBLINGS: u32 = 6;

/// Definition: the most season steps, `12 · 2⁶` (plan of #796): past
/// e ≈ 0.95 the perihelion passage is resolved more coarsely.
pub const MAX_STEPS: usize = BASE_STEPS << MAX_DOUBLINGS;

/// Definition: how close the midpoint mean of `(a/r)²` over the steps must
/// come to the orbit mean `1/√(1 − e²)`, relative (study 42 § 8).
const STEP_TOLERANCE: f64 = 2e-5;

/// The equal-time season steps of an orbit: `K` steps equal in mean
/// anomaly, the first starting at the northern spring equinox (true
/// longitude `λ = ν + λ_P = 0`, `λ_P` the longitude of perihelion from
/// that equinox).
///
/// Each step's light is its exact time mean, not its midpoint value:
/// Kepler's second law gives `dM = (r/a)² dν / √(1 − e²)`, so the mean of
/// `(a/r)²` over a step is `Δν / (ΔM √(1 − e²))`, and the steps sum to the
/// orbit mean `1/√(1 − e²)` at any `e` and `K`. The step's declination is
/// taken at the middle of its `Δν`. `K` sets only the seasonal resolution:
/// the smallest `12 · 2ʲ` (`j` 0 to 6) whose midpoint mean of `(a/r)²` is
/// within [`STEP_TOLERANCE`] of the orbit mean: 12 up to e = 0.3, 48 at
/// 0.5, 96 at 0.7, and [`MAX_STEPS`] at most.
#[derive(Clone, Debug)]
pub struct Seasons {
    factors: Vec<f64>,
    declinations: Vec<Radian>,
}

impl Seasons {
    /// The steps of an orbit of eccentricity `e` (below 1, a bound orbit;
    /// at 1 the factors are infinite) at `obliquity`, with its perihelion
    /// at true longitude `perihelion` from the northern spring equinox.
    pub fn new(obliquity: Radian, e: Fraction, perihelion: Radian) -> Self {
        let k_steps = step_count(e);
        let root = (1.0 - e.get() * e.get()).sqrt();
        let width = TAU / k_steps as f64;
        let start = mean_anomaly(-perihelion.0, e);
        let bounds: Vec<f64> = (0..=k_steps)
            .map(|j| {
                let mean = Radian(start + j as f64 * width);
                true_anomaly(eccentric_anomaly(mean, e), e).0
            })
            .collect();
        let (factors, declinations) = bounds
            .windows(2)
            .map(|w| {
                let middle = 0.5 * (w[0] + w[1]) + perihelion.0;
                (
                    (w[1] - w[0]) / (width * root),
                    declination(obliquity, Radian(middle)),
                )
            })
            .unzip();
        Self {
            factors,
            declinations,
        }
    }

    /// The number of steps `K`.
    pub fn steps(&self) -> usize {
        self.factors.len()
    }

    /// The exact time mean of `(a/r)²` over step `k`, the factor on every
    /// star's circular flux.
    pub fn distance_factor(&self, k: usize) -> f64 {
        self.factors[k]
    }

    /// The star's declination at the middle of step `k`'s true-anomaly
    /// span.
    pub fn declination(&self, k: usize) -> Radian {
        self.declinations[k]
    }
}

/// The smallest `12 · 2ʲ` whose midpoint mean of `(a/r)²`, `r/a = 1 −
/// e cos E` (Vladilo et al. 2013 eq. A24), is within [`STEP_TOLERANCE`] of
/// `1/√(1 − e²)`, capped at [`MAX_STEPS`].
fn step_count(e: Fraction) -> usize {
    let exact = 1.0 / (1.0 - e.get() * e.get()).sqrt();
    (0..=MAX_DOUBLINGS)
        .map(|j| BASE_STEPS << j)
        .find(|&k_steps| {
            let mean = (0..k_steps)
                .map(|i| {
                    let m = Radian((i as f64 + 0.5) * TAU / k_steps as f64);
                    let r = 1.0 - e.get() * eccentric_anomaly(m, e).0.cos();
                    1.0 / (r * r)
                })
                .sum::<f64>()
                / k_steps as f64;
            (mean / exact - 1.0).abs() <= STEP_TOLERANCE
        })
        .unwrap_or(MAX_STEPS)
}

#[cfg(test)]
#[path = "insolation_tests.rs"]
mod tests;
