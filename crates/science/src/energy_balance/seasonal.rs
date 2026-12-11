//! The seasonal energy balance of a planet's surface by latitude, with a
//! land and a sea column in every band, solved in closed form: no time
//! stepping, no spin-up.
//!
//! Source: North, Cahalan & Coakley 1981 (*Rev. Geophys. Space Phys.* 19,
//! 91; NCC81), § 3, eqs. 54–59: two columns per band coupled by `ν`, the
//! zonal mean `f_L T_L + f_W T_W` (eq. 56). With the co-albedo held at the
//! annual edge of the ice sheets the problem is linear, and each Legendre mode `n` and
//! harmonic `k` of the year responds as a damped slab (NCC81 eq. 58;
//! Battisti's lecture notes, eqs. 34–36):
//!
//! ```text
//! f_L (Lₙ + i k ω C_L) T_L + ν (T_L − T_W) = f_L Q Ĥ
//! f_W (Lₙ + i k ω C_W) T_W + ν (T_W − T_L) = f_W Q Ĥ
//! Lₙ = n(n + 1) D + B,   ω = 2π / year
//! ```
//!
//! NCC81's coupling `(ν / f)(T_L − T_W)` multiplied by each column's share
//! `f`, so that a missing column is a limit, not a division by zero. The
//! sea's capacity steps at the ice line (ice-covered sea counts as land),
//! so `C_W` is a Galerkin matrix over modes 0–6. A discrete Fourier
//! transform over the equal-time season steps is exact for the discrete
//! periodic problem. Study 42 of the Wiki, § 7–8; reader's page
//! `docs/science/energy-balance-climate.md`, "The seasons".

use super::annual::{Annual, AnnualIce, Edge, IceExtent, Orientation, SHAPE_MODES};
use super::insolation::{
    AnnualInsolation, MODES, Seasons, daily_insolation, integrate, legendre, legendre_integral,
    legendre_slope,
};
use crate::constants::PASCALS_PER_BAR;
use crate::radiation::gases::PartialPressures;
use crate::units::{
    Fraction, JoulePerSquareMetreKelvin, Kelvin, KilogramPerCubicMetre, Metre,
    MetrePerSecondSquared, Radian, Second, WattPerSquareMetre, WattPerSquareMetreKelvin,
};
use std::f64::consts::TAU;

/// Calibration: the land–sea coupling `ν`, 0.97 W m⁻² K⁻¹, in NCC81's
/// form `(ν / f)(T_L − T_W)`. Fitted on NCC81's observed northern
/// seasonal `P₁` mode, 15.5 °C (Table I, `−13.2 cos 2πt − 8.1 sin 2πt`),
/// in the model that runs: ice-covered sea counts as land, its capacity
/// stepping at the annual edge `x_s`, with Earth's law inputs (`D_E`,
/// `B = 1.98`, `Q = 340.25`, the solver's co-albedos, the edge at 288 K),
/// `f_L = 0.40`, land `c_p p/g + C_SOLID` and sea 75 m plus the air
/// (`ncc81_northern_mode`; study 42, § 7;
/// `docs/science/energy-balance-climate.md#calibrations`).
/// Study 42's first fit, with one uniform sea capacity, gave 0.54. NCC81
/// give no number ("ν very nearly zero"); Paul 1996 has no land–sea term;
/// North, Mengel & Short 1983 and North & Kim 2017 were not reached. The
/// lag then comes out at 38.1 days against the observed 32, a departure,
/// and the southern mode at 8.7 °C (NCC81: "about 8 °C").
pub const NU: WattPerSquareMetreKelvin = WattPerSquareMetreKelvin(0.97);

/// Calibration: the depth of the sea's mixed layer, 75 m, NCC81's and
/// North, Mengel & Short 1983's ("a wind-mixed ocean layer 75 m deep",
/// WK97 p. 265), the value with which NCC81's seasonal mode is reproduced.
/// A modelling choice in every source (WK97 take 50 m, fitted to their
/// amplitudes); the observed global mean depth (de Boyer Montégut et al.
/// 2004) was not reached (study 42, § 7; `docs/science/
/// energy-balance-climate.md`, "Calibrations").
pub const MIXED_LAYER_DEPTH: Metre = Metre(75.0);

/// Calibration: the seasonal heat capacity of the ground under a land
/// column, 1 × 10⁶ J m⁻² K⁻¹: Vladilo et al. 2013's order of magnitude
/// for "a layer of rock or ice with Δl = 0.5 m" (ApJ 767, 65, eq. A2).
/// No other value of the ground's seasonal capacity was searched for a
/// planet in general (study 42, § 7; `docs/science/
/// energy-balance-climate.md`, "Calibrations"). It keeps a finite
/// capacity on an airless body.
pub const C_SOLID: JoulePerSquareMetreKelvin = JoulePerSquareMetreKelvin(1e6);

/// Source: the specific heat of seawater the model takes, TEOS-10's
/// `c_p0 = 3991.867 957 119 63 J kg⁻¹ K⁻¹`, an exact definition (IOC, SCOR
/// & IAPSO 2010, *The international thermodynamic equation of seawater –
/// 2010*, Manuals and Guides 56, eq. 3.3.3, p. 27), with `c_p0 Θ` "the
/// 'heat content' per unit mass of seawater" (appendix A.14, p. 99).
pub const SEAWATER_HEAT_CAPACITY: f64 = 3_991.867_957_119_63;

/// Source: the reference density of seawater, 1035 kg m⁻³, the constant
/// density `ρ₀` by which ocean models divide their continuity equation
/// (TEOS-10 manual, appendix A.21, p. 117, after Griffies 2004). Applying
/// this whole-ocean reference to the mixed layer is the model's choice: it
/// reproduces NCC81's 4.7 B years over 75 m to 0.04 %
/// (`docs/science/energy-balance-climate.md`, "The seasons").
pub const SEAWATER_REFERENCE_DENSITY: KilogramPerCubicMetre = KilogramPerCubicMetre(1_035.0);

/// Definition: the published bands, 36 equal in `x = sin φ` (18 per
/// hemisphere), from south to north (plan of #796).
pub const ZONAL_BANDS: usize = 36;

/// Definition: the published season steps, the calendar's twelve months,
/// the first starting at the northern spring equinox (plan of #796).
pub const SEASON_STEPS: usize = 12;

/// Definition: the unknowns of one harmonic, two columns times
/// [`MODES`].
const UNKNOWNS: usize = 2 * MODES;

/// The heat capacities of a band's two columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Columns {
    /// Land: the air column and the ground, `c_p p/g + C_SOLID`.
    pub land: JoulePerSquareMetreKelvin,
    /// Sea: the mixed layer and the air column, `ρ₀ c_p0 h + c_p p/g`.
    pub sea: JoulePerSquareMetreKelvin,
}

impl Columns {
    /// The columns under `air` (its vapour left out, as in
    /// [`super::diffusion::diffusion`]) at surface `gravity`, the air's
    /// heat capacity read at the global mean surface `temperature`
    /// ([`PartialPressures::dry_heat_capacity`]; study 45, § 4). Source:
    /// Vladilo et al. 2013, eqs. A1–A2: the air's capacity `c_p p / g`
    /// ("C_atm = 10.1 × 10⁶ J m⁻² K⁻¹" for Earth), the land's
    /// `C_solid + C_atm`; NCC81's sea, a 75 m mixed layer
    /// ([`MIXED_LAYER_DEPTH`], [`SEAWATER_REFERENCE_DENSITY`],
    /// [`SEAWATER_HEAT_CAPACITY`]) under the same air (study 42, § 7). An
    /// airless body keeps [`C_SOLID`] on land and the layer at sea.
    pub fn of(air: &PartialPressures, gravity: MetrePerSecondSquared, temperature: Kelvin) -> Self {
        let dry = PartialPressures { h2o: 0.0, ..*air };
        let pressure = dry.total() * PASCALS_PER_BAR;
        let air_column = if pressure > 0.0 {
            dry.dry_heat_capacity(temperature) * pressure / gravity.0
        } else {
            0.0
        };
        let layer = SEAWATER_REFERENCE_DENSITY.0 * SEAWATER_HEAT_CAPACITY * MIXED_LAYER_DEPTH.0;
        Self {
            land: JoulePerSquareMetreKelvin(air_column + C_SOLID.0),
            sea: JoulePerSquareMetreKelvin(layer + air_column),
        }
    }
}

/// Definition: the band edges, one more than the bands (the south pole,
/// the 35 interior edges, the north pole).
pub const ZONAL_EDGES: usize = ZONAL_BANDS + 1;

/// The seasonal surface temperature: [`ZONAL_BANDS`] rows from south to
/// north, each the band's mean over `x` at every [`SEASON_STEPS`] step
/// (the mean of the internal steps it holds), for land and sea, and the
/// zonal mean, its transport and the absorbed sunlight that go with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    /// Land, per band and step.
    pub land: Vec<[Kelvin; SEASON_STEPS]>,
    /// Sea, per band and step.
    pub sea: Vec<[Kelvin; SEASON_STEPS]>,
    /// `T̄ = f_L T_L + f_W T_W` at the [`ZONAL_EDGES`] band edges, south
    /// to north.
    pub edge_mean: Vec<[Kelvin; SEASON_STEPS]>,
    /// The northward transport over `2πa²`, `−D (1 − x²) ∂T̄/∂x`, at the
    /// [`ZONAL_EDGES`] band edges: zero at the poles.
    pub edge_flux: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
    /// Definition: `modes[i][n]` is `aₙ`, K, the coefficient of the
    /// Legendre polynomial `Pₙ(x)` (`n` = 0 to 6, `x = sin φ`) in the zonal
    /// mean `T̄ = (1 − f_W) T_L + f_W T_W` (NCC81 eq. 56), averaged over the
    /// internal steps of season step `i`: `T̄(x) = Σ aₙ Pₙ(x)` anywhere in
    /// `[−1, 1]`, the field [`Self::edge_mean`] and [`Self::edge_flux`] are
    /// read from (to rounding, the profile being linear in the modes).
    pub modes: [[f64; MODES]; SEASON_STEPS],
    /// Absorbed sunlight, `Σ fluxes · distance_factor · daily_insolation
    /// · a(x)`, per band (its mean over `x`) and step (the mean of the
    /// internal steps).
    pub absorbed: Vec<[WattPerSquareMetre; SEASON_STEPS]>,
}

/// The sunlight a planet absorbs: its co-albedo (free, or under ice) and
/// the breaks of every integral over `x` (the ice edges, the polar circle).
struct Sunlight {
    free: f64,
    ice_albedo: f64,
    ice: Vec<(f64, f64)>,
}

impl Sunlight {
    fn new(annual: &Annual, extent: &IceExtent) -> Self {
        Self {
            free: annual.free.get(),
            ice_albedo: annual.ice.get(),
            ice: ice_intervals(extent.edge),
        }
    }

    /// The co-albedo at `x`.
    fn co_albedo(&self, x: f64) -> f64 {
        if self.ice.iter().any(|&(a, b)| x >= a && x <= b) {
            self.ice_albedo
        } else {
            self.free
        }
    }

    /// The breaks of an integral over `x` at declination `delta`: the ice
    /// edges and the polar circle.
    fn breaks(&self, delta: Radian) -> Vec<f64> {
        let mut breaks: Vec<f64> = self.ice.iter().flat_map(|&(a, b)| [a, b]).collect();
        if delta.0 != 0.0 {
            let circle = delta.0.cos();
            breaks.extend([-circle, circle]);
        }
        breaks
    }

    /// The absorbed sunlight at `x`, of a star flux `light` (distance
    /// factor included), W m⁻².
    fn absorbed(&self, light: f64, delta: Radian, x: f64) -> f64 {
        let latitude = Radian(x.clamp(-1.0, 1.0).asin());
        light * daily_insolation(latitude, delta) * self.co_albedo(x)
    }
}

/// The seasonal land and sea profile of a planet. `annual` and `ins` are
/// its annual balance and insolation, `ice` its annual ice: its sheets
/// set the co-albedo of every step, shared by both columns, and the sea
/// takes land's capacity inside its ice line, frozen where it is cold
/// whatever the sheets (#1018); `seasons` its equal-time steps, `fluxes` the
/// circular-orbit flux of each star at the planet, W m⁻² (`S₀/4` each,
/// [`Seasons::distance_factor`] carrying the eccentricity), `ocean` the
/// sea's share of every band, `mean` the solver's global mean and `year`
/// the orbit's period.
///
/// Each step's forcing, `Σ fluxes · distance_factor · daily_insolation ·
/// a(x)`, is projected on modes 0–6 over `x ∈ [−1, 1]`, transformed over
/// the steps, and solved per harmonic `k ≥ 1` as a 14 × 14 complex
/// Galerkin system. The annual part (`k = 0`) is [`Annual`]'s own mode
/// solution with `mean` as mode 0, so the 12-step means of land and sea
/// are equal and are the fixed point's profile.
///
/// `None` when the profile leaves the model's domain: a band of land or
/// sea, or the zonal mean at a band edge (the poles included), at or
/// below 0 K at any step. The linear balance gets there where
/// `B + 6D` is far below Earth's (a column at a shoulder or a plateau of
/// its outgoing flux, a fast rotator), and more modes make it colder, not
/// warmer; published balances refuse what lies outside their domain and
/// clamp nothing (Wiki study 78, §§ 2, 5 and 7;
/// `docs/science/energy-balance-climate.md`, "Where the model stops").
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one seasonal solve, the plan's interface"
)]
pub fn seasonal(
    annual: &Annual,
    ins: &AnnualInsolation,
    ice: &AnnualIce,
    seasons: &Seasons,
    fluxes: &[f64],
    ocean: Fraction,
    columns: Columns,
    mean: Kelvin,
    year: Second,
) -> Option<Profile> {
    let solution = solve(
        annual, ins, ice, seasons, fluxes, ocean, columns, mean, year,
    );
    let steps = seasons.steps();
    let land = solution.samples(|h| &h.land, steps);
    let sea = solution.samples(|h| &h.sea, steps);
    let per = steps / SEASON_STEPS;
    let h = 2.0 / ZONAL_BANDS as f64;
    let bands: Vec<[f64; MODES]> = (0..ZONAL_BANDS)
        .map(|b| {
            let low = -1.0 + b as f64 * h;
            std::array::from_fn(|n| legendre_integral(n, low, low + h) / h)
        })
        .collect();
    // Averages `value` over the `per` internal steps of each season step.
    let step_mean = |value: &dyn Fn(usize) -> f64| -> [f64; SEASON_STEPS] {
        std::array::from_fn(|i| (i * per..(i + 1) * per).map(value).sum::<f64>() / per as f64)
    };
    let profile = |samples: &[[f64; MODES]]| -> Vec<[Kelvin; SEASON_STEPS]> {
        bands
            .iter()
            .map(|weights| {
                let row = step_mean(&|j| samples[j].iter().zip(weights).map(|(c, w)| c * w).sum());
                row.map(Kelvin)
            })
            .collect()
    };

    // The zonal mean's modes, `(1 − f_W) land + f_W sea`, at the edges.
    let f_w = ocean.get();
    let zonal: Vec<[f64; MODES]> = land
        .iter()
        .zip(&sea)
        .map(|(l, w)| std::array::from_fn(|n| (1.0 - f_w) * l[n] + f_w * w[n]))
        .collect();
    let by_mode: [[f64; SEASON_STEPS]; MODES] =
        std::array::from_fn(|n| step_mean(&|j| zonal[j][n]));
    let modes = std::array::from_fn(|i| std::array::from_fn(|n| by_mode[n][i]));
    let edges: Vec<f64> = (0..ZONAL_EDGES).map(|e| -1.0 + e as f64 * h).collect();
    let edge_mean = edges
        .iter()
        .map(|&x| {
            step_mean(&|j| {
                zonal[j]
                    .iter()
                    .enumerate()
                    .map(|(n, c)| c * legendre(n, x))
                    .sum()
            })
            .map(Kelvin)
        })
        .collect();
    let edge_flux = edges
        .iter()
        .map(|&x| {
            step_mean(&|j| {
                -annual.d.0
                    * zonal[j]
                        .iter()
                        .enumerate()
                        .map(|(n, c)| c * legendre_slope(n, x))
                        .sum::<f64>()
            })
            .map(WattPerSquareMetre)
        })
        .collect();

    // The band means of the forcing itself, not of its 7-mode projection,
    // which rings in the polar night.
    let sunlight = Sunlight::new(annual, &ice.sheets);
    let flux: f64 = fluxes.iter().sum();
    let lit: Vec<Vec<f64>> = (0..steps)
        .map(|j| {
            let delta = seasons.declination(j);
            let light = flux * seasons.distance_factor(j);
            let breaks = sunlight.breaks(delta);
            (0..ZONAL_BANDS)
                .map(|b| {
                    let low = -1.0 + b as f64 * h;
                    integrate(
                        |x| sunlight.absorbed(light, delta, x),
                        low,
                        low + h,
                        &breaks,
                    ) / h
                })
                .collect()
        })
        .collect();
    let absorbed = (0..ZONAL_BANDS)
        .map(|b| step_mean(&|j| lit[j][b]).map(WattPerSquareMetre))
        .collect();

    let (land, sea) = (profile(&land), profile(&sea));
    if !in_domain(&[&land, &sea, &edge_mean]) {
        return None;
    }
    Some(Profile {
        land,
        sea,
        edge_mean,
        edge_flux,
        modes,
        absorbed,
    })
}

/// Whether every temperature of `fields` (land and sea by band, the
/// band edges with the poles) is above 0 K; a NaN is out too.
fn in_domain(fields: &[&Vec<[Kelvin; SEASON_STEPS]>]) -> bool {
    fields
        .iter()
        .copied()
        .flatten()
        .flatten()
        .all(|t| t.0 > 0.0)
}

/// A complex number, the amplitude and phase of a harmonic.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Complex {
    pub(super) re: f64,
    pub(super) im: f64,
}

impl Complex {
    /// Definition: zero.
    const ZERO: Self = Self { re: 0.0, im: 0.0 };

    fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    fn real(re: f64) -> Self {
        Self { re, im: 0.0 }
    }

    /// `e^{iθ}`.
    fn unit(theta: f64) -> Self {
        Self::new(theta.cos(), theta.sin())
    }

    pub(super) fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    #[cfg(test)]
    pub(super) fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }

    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }

    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }

    fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }

    fn scale(self, s: f64) -> Self {
        Self::new(self.re * s, self.im * s)
    }

    fn div(self, o: Self) -> Self {
        let d = o.re * o.re + o.im * o.im;
        Self::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
}

/// One harmonic `k` of the year: the forcing's modes and the two
/// columns' responses, K.
#[derive(Clone, Debug)]
pub(super) struct Harmonic {
    #[cfg(test)]
    pub(super) forcing: [Complex; MODES],
    pub(super) land: [Complex; MODES],
    pub(super) sea: [Complex; MODES],
}

/// The harmonics `k = 0` to `K/2` of a seasonal solve.
#[derive(Clone, Debug)]
pub(super) struct Solution {
    pub(super) harmonics: Vec<Harmonic>,
}

impl Solution {
    /// The column's modes at each of the `steps` internal steps: the
    /// inverse transform of a real series (the Nyquist harmonic counted
    /// once).
    fn samples(
        &self,
        column: impl Fn(&Harmonic) -> &[Complex; MODES],
        steps: usize,
    ) -> Vec<[f64; MODES]> {
        (0..steps)
            .map(|j| {
                std::array::from_fn(|n| {
                    self.harmonics
                        .iter()
                        .enumerate()
                        .map(|(k, harmonic)| {
                            let value = column(harmonic)[n];
                            if k == 0 {
                                value.re
                            } else {
                                let turn = Complex::unit(TAU * (k * j) as f64 / steps as f64);
                                let weight = if 2 * k == steps { 1.0 } else { 2.0 };
                                weight * value.mul(turn).re
                            }
                        })
                        .sum()
                })
            })
            .collect()
    }
}

/// The ice's intervals of `x ∈ [−1, 1]`.
pub(super) fn ice_intervals(edge: Edge) -> Vec<(f64, f64)> {
    match edge {
        Edge::None => Vec::new(),
        Edge::Cap(s) => vec![(-1.0, -s), (s, 1.0)],
        Edge::Belt(s) => vec![(-s, s)],
        Edge::Global => vec![(-1.0, 1.0)],
    }
}

/// The edge as [`Annual::mode`]'s `s`: the edge itself, or, with no ice
/// or ice everywhere, the end of the orientation that gives it.
fn edge_share(edge: Edge, orientation: Orientation) -> f64 {
    match (edge, orientation) {
        (Edge::Cap(s) | Edge::Belt(s), _) => s,
        (Edge::None, Orientation::Cap) | (Edge::Global, Orientation::Belt) => 1.0,
        (Edge::None, Orientation::Belt) | (Edge::Global, Orientation::Cap) => 0.0,
    }
}

/// The harmonics of the seasonal solve ([`seasonal`]'s inputs).
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one seasonal solve"
)]
pub(super) fn solve(
    annual: &Annual,
    ins: &AnnualInsolation,
    ice: &AnnualIce,
    seasons: &Seasons,
    fluxes: &[f64],
    ocean: Fraction,
    columns: Columns,
    mean: Kelvin,
    year: Second,
) -> Solution {
    let steps = seasons.steps();
    let extent = &ice.sheets;
    let sunlight = Sunlight::new(annual, extent);
    let frozen = ice_intervals(ice.line);
    let flux: f64 = fluxes.iter().sum();

    // Each step's forcing on modes 0–6, W m⁻² (the Legendre coefficients,
    // `(2n + 1)/2 ∫ Pₙ F dx`).
    let forcing: Vec<[f64; MODES]> = (0..steps)
        .map(|j| {
            let delta = seasons.declination(j);
            let light = flux * seasons.distance_factor(j);
            let breaks = sunlight.breaks(delta);
            std::array::from_fn(|n| {
                let weight = (2 * n + 1) as f64 / 2.0;
                weight
                    * integrate(
                        |x| legendre(n, x) * sunlight.absorbed(light, delta, x),
                        -1.0,
                        1.0,
                        &breaks,
                    )
            })
        })
        .collect();

    // The sea's capacity matrix: `C_sea` where the sea is free, land's
    // capacity under ice.
    let sea_capacity: [[f64; MODES]; MODES] = std::array::from_fn(|n| {
        std::array::from_fn(|m| {
            let under_ice: f64 = frozen
                .iter()
                .map(|&(a, b)| integrate(|x| legendre(n, x) * legendre(m, x), a, b, &[]))
                .sum();
            let diagonal = if n == m { columns.sea.0 } else { 0.0 };
            diagonal + (2 * n + 1) as f64 / 2.0 * (columns.land.0 - columns.sea.0) * under_ice
        })
    });

    let f_w = ocean.get();
    let f_l = 1.0 - f_w;
    let nu = NU.0;
    let omega = TAU / year.0;

    let orientation = annual.orientation(ins);
    // Never NaN or infinite, as `annual::share` (#1247).
    let s = Fraction::clamped(edge_share(extent.edge, orientation))
        .expect("an edge of finite coefficients");
    let mut fixed = [Complex::ZERO; MODES];
    fixed[0] = Complex::real(mean.0);
    for &n in &SHAPE_MODES {
        fixed[n] = Complex::real(annual.mode(n, s, ins).0);
    }

    let half = steps / 2;
    let harmonics = (0..=half)
        .map(|k| {
            let transformed: [Complex; MODES] = std::array::from_fn(|n| {
                forcing
                    .iter()
                    .enumerate()
                    .fold(Complex::ZERO, |sum, (j, f)| {
                        let turn = Complex::unit(-TAU * (k * j) as f64 / steps as f64);
                        sum.add(turn.scale(f[n]))
                    })
                    .scale(1.0 / steps as f64)
            });
            if k == 0 {
                return Harmonic {
                    #[cfg(test)]
                    forcing: transformed,
                    land: fixed,
                    sea: fixed,
                };
            }
            let frequency = omega * k as f64;
            let mut matrix = [[Complex::ZERO; UNKNOWNS]; UNKNOWNS];
            let mut rhs = [Complex::ZERO; UNKNOWNS];
            for n in 0..MODES {
                let damping = annual.damping(n);
                let (land, sea) = (n, MODES + n);
                matrix[land][land] =
                    Complex::new(f_l * damping + nu, f_l * frequency * columns.land.0);
                matrix[land][sea] = Complex::real(-nu);
                matrix[sea][land] = Complex::real(-nu);
                for m in 0..MODES {
                    let storage = Complex::new(0.0, f_w * frequency * sea_capacity[n][m]);
                    matrix[sea][MODES + m] = matrix[sea][MODES + m].add(storage);
                }
                matrix[sea][sea] = matrix[sea][sea].add(Complex::real(f_w * damping + nu));
                rhs[land] = transformed[n].scale(f_l);
                rhs[sea] = transformed[n].scale(f_w);
            }
            let x = gauss(matrix, rhs);
            Harmonic {
                #[cfg(test)]
                forcing: transformed,
                land: std::array::from_fn(|n| x[n]),
                sea: std::array::from_fn(|n| x[MODES + n]),
            }
        })
        .collect();
    Solution { harmonics }
}

/// `A x = b` by Gaussian elimination with partial pivoting.
fn gauss(
    mut a: [[Complex; UNKNOWNS]; UNKNOWNS],
    mut b: [Complex; UNKNOWNS],
) -> [Complex; UNKNOWNS] {
    for col in 0..UNKNOWNS {
        let pivot = (col..UNKNOWNS)
            .max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))
            .unwrap_or(col);
        a.swap(col, pivot);
        b.swap(col, pivot);
        for row in col + 1..UNKNOWNS {
            let factor = a[row][col].div(a[col][col]);
            if factor == Complex::ZERO {
                continue;
            }
            let pivot_row = a[col];
            for (value, above) in a[row].iter_mut().zip(pivot_row).skip(col) {
                *value = value.sub(factor.mul(above));
            }
            b[row] = b[row].sub(factor.mul(b[col]));
        }
    }
    let mut x = [Complex::ZERO; UNKNOWNS];
    for row in (0..UNKNOWNS).rev() {
        let mut sum = b[row];
        for c in row + 1..UNKNOWNS {
            sum = sum.sub(a[row][c].mul(x[c]));
        }
        x[row] = sum.div(a[row][row]);
    }
    x
}

#[cfg(test)]
#[path = "seasonal_tests.rs"]
mod tests;
