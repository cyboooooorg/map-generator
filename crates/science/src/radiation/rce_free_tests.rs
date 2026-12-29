//! Tests of the equilibrium that sets the surface temperature
//! ([`solve_rce_free`], Wiki study 83): Robinson & Catling's (2012) grey
//! radiative-convective column, whose surface temperature and boundary
//! are known in closed form; Manabe & Strickler's (1964) budgets on
//! Earth's column; the ground's block.
//!
//! The grey column (Robinson & Catling 2012, ApJ 757, 104, § 2.6, "the
//! simplest radiative-convective model"): no light absorbed in the air,
//! all of it, `F`, at the ground; `τ = τ0 (p/p0)^n` (eq. 6); the dry
//! adiabat `T = T0 (p/p0)^β` under the boundary `τ_rc` (eq. 7). Above it
//! `σT⁴ = (F/2)(1 + Dτ)` and `F↑ = (F/2)(2 + Dτ)` (eqs. 24, 25); under it
//! the upward flux from the ground at `T0` (eq. 12),
//! `F↑(τ) = σT0⁴ [e^(−D(τ0−τ)) + e^(Dτ) (Dτ0)^(−a) (Γ(1+a, Dτ) − Γ(1+a, Dτ0))]`,
//! `a = 4β/n` (eq. 13). Temperature and upward flux continuous at `τ_rc`
//! (eqs. 27, 28), divided one by the other, give eq. 30 with `x = Dτ_rc`,
//! `X = Dτ0`:
//!
//! `(X/x)^a e^(−(X−x)) [1 + e^X X^(−a) (Γ(1+a, x) − Γ(1+a, X))] = (2+x)/(1+x)`.
//!
//! With `a = 1`, `Γ(2, y) = e^(−y)(1 + y)` and the left side is
//! `(1+x)/x − e^(−(X−x))/x`, so eq. 30 is `e^(X−x) = 1 + x`:
//! `X = x + ln(1 + x)`. Then eq. 27 gives `σT0⁴ = (F/2)(1 + x) X/x`.
//! Cross-checked when the test was written: eq. 30 solved by quadrature
//! agrees with that closed form, and for `X → ∞` it tends to
//! eq. 31, whose roots for `a` = 0.3, 0.4, 0.5 are `Dτ_rc` = 0.097,
//! 0.240, 0.481, under one as § 3.1 says, above Sagan's boundary
//! `x/(1+x) = a` (0.43, 0.67, 1.0) as § 3.1 says, and without a root at
//! `a = 1`, where the grey radiative equilibrium is nowhere unstable
//! (eq. 32): the convection here is the ground's alone.

use super::*;
use crate::constants::{STANDARD_GRAVITY, STEFAN_BOLTZMANN};
use crate::orbit::EARTH_EQUILIBRIUM;
use crate::radiation::column::{column_temperatures, skin_temperature};
use crate::radiation::ozone::EARTH_OZONE_COLUMN;
use crate::radiation::spectrum::DIFFUSIVITY;
use crate::radiation::test_points::{
    EARTH_CO_ALBEDOS, EARTH_Q, EARTH_SURFACE_K, earth_heating, earth_upper_air,
};
use crate::water::vapour_saturation_bar;

/// Source: the dry adiabat's exponent of a diatomic air, `β = (γ − 1)/γ`
/// with `γ = 7/5` (Robinson & Catling 2012, eqs. 7 and 9: five degrees of
/// freedom; `α` = 1, the dry adiabat of eq. 10).
const BETA: f64 = 2.0 / 7.0;

/// Definition: the power of the optical depth in pressure,
/// `τ = τ0 (p/p0)^n` (Robinson & Catling 2012, eq. 6), 8/7, so that
/// `4β/n = 1` and the incomplete gamma function of eq. 30 is
/// `Γ(2, y) = e^(−y)(1 + y)`; within the 1 to 2 of their § 2.2.
const DEPTH_POWER: f64 = 8.0 / 7.0;

/// Definition: the grey column's radiative-convective boundary,
/// `Dτ_rc = 1`, Robinson & Catling's (2012, § 3.1) line between deep and
/// shallow tropospheres.
const BOUNDARY_DEPTH: f64 = 1.0;

/// Definition: the grey column's levels per decade of pressure, 50.
/// The surface found strays from `T0` by −0.070, +0.005, +0.015,
/// +0.058, +0.059 and −0.325 K on 20, 50, 100, 200, 400 and 800 levels a
/// decade, each held solve started from the search's start: each level of
/// a held solve keeps a gain under its tolerance, a temperature error
/// `tolerance / λ_i` that grows as the levels thin and, at 800, moves the
/// top of the ground's block by 2 levels. 50 levels resolve the column
/// within that error.
const GREY_LEVELS_PER_DECADE: usize = 50;

/// Definition: the decades of pressure from the grey column's ground to
/// its top level (`Dτ` = 6.3e-4 there; the air above is one isothermal
/// layer, as the climate's column takes it).
const GREY_DECADES: usize = 3;

/// Definition: the grey column's ground, bar (only `p / p0` enters).
const GREY_SURFACE_BAR: f64 = 1.0;

/// Source: the accuracy the climate's surface temperature is held to,
/// 0.1 K (#1310's criterion, Wiki study 83 decision 6).
const ACCURACY_K: f64 = 0.1;

/// Definition: how close, as a share of its terms, eq. 30 must hold at
/// its closed-form root, the rounding of a few operations on doubles.
const ROUNDING: f64 = 1e-12;

/// Source: the power of the optical depth in pressure, `τ ∝ p²`
/// (Robinson & Catling 2012, eq. 6 and the text under it: `n = 2` for a
/// collision-induced or pressure-broadened opacity, `n` typically from 1
/// to 2):
/// with it the grey radiative equilibrium falls faster than the dry
/// adiabat where `Dτ > 4β/(n − 4β)` (eq. 32), so deep in the column.
const DEEP_POWER: f64 = 2.0;

/// Definition: the deep grey column's whole depth `Dτ0`, a thick air whose
/// radiative equilibrium is unstable from its ground up to `Dτ = 4/3`
/// (eq. 32 with [`DEEP_POWER`]).
const DEEP_DEPTH: f64 = 10.0;

/// Definition: the levels of the deep grey column that take the light,
/// its lowest tenth of a decade (5 at [`GREY_LEVELS_PER_DECADE`]), the
/// ground none: warmed by it, they make a stable layer over the ground.
const HEATED_LEVELS: usize = GREY_LEVELS_PER_DECADE / 10;

/// Definition: how much warmer than the held ground's adiabat the
/// radiative equilibrium (Robinson & Catling 2012, eq. 24) is at the top
/// of the heated levels, 3 %: the adiabat is held `1 − 1/1.03` = 2.9 %
/// under it. Bounded by 0, under which the heated air would sit on the
/// adiabat with no stable layer, and by 6.5 %, the fall of eq. 24's ratio
/// to the adiabat, `¼ ln(1 + Dτ0 σ²) − β ln σ`, from the heated levels'
/// top (σ = 0.794) to its least at `σ = (β / (5 − 10β))^½` = 0.365
/// (`e^0.0634`), over which it would never fall under the adiabat.
const HELD_UNDER: f64 = 0.03;

/// The grey column's whole depth `Dτ0 = Dτ_rc + ln(1 + Dτ_rc)`: eq. 30's
/// closed form at `4β/n = 1` (the module's documentation).
fn ground_depth() -> f64 {
    BOUNDARY_DEPTH + BOUNDARY_DEPTH.ln_1p()
}

/// Robinson & Catling's (2012) eq. 30 at `4β/n = 1`, left side less right
/// side, for `x = Dτ_rc` and `big_x = Dτ0`, with `Γ(2, y) = e^(−y)(1 + y)`.
fn eq30(x: f64, big_x: f64) -> f64 {
    let gamma2 = |y: f64| (-y).exp() * (1.0 + y);
    let left =
        big_x / x * (x - big_x).exp() * (1.0 + big_x.exp() / big_x * (gamma2(x) - gamma2(big_x)));
    left - (2.0 + x) / (1.0 + x)
}

/// A grey two-stream column (Robinson & Catling 2012, eqs. 1 and 2),
/// swept as the climate's column is: each layer's transmission
/// `e^(−D Δτ)` and mean Planck flux `½ (σT_j⁴ + σT_(j+1)⁴)`, the ground
/// black at level 0's temperature, the air above the top level one
/// isothermal layer; the net flux in each layer's middle through a half
/// of its depth at that half's mean Planck flux. `depth` is each level's `Dτ`.
struct Grey {
    depth: Vec<f64>,
    temperature: Vec<f64>,
}

impl Radiator for Grey {
    type Work = ();

    fn set_temperature(&mut self, level: usize, t_k: f64) {
        self.temperature[level] = t_k;
    }

    fn fluxes(&self, _: &mut (), out: &mut LevelFluxes) {
        let n = self.depth.len() - 1;
        let planck = |i: usize| STEFAN_BOLTZMANN * self.temperature[i].powi(4);
        // Definition: dB/dT = 4σT³.
        let dplanck = |i: usize| 4.0 * STEFAN_BOLTZMANN * self.temperature[i].powi(3);
        for v in [&mut out.up, &mut out.down, &mut out.lambda] {
            v.clear();
            v.resize(n + 1, 0.0);
        }
        out.middle.clear();
        out.middle.resize(n, 0.0);
        let through = |j: usize| (self.depth[j + 1] - self.depth[j]).exp();
        out.up[0] = planck(0);
        for j in 0..n {
            let (t, mid) = (through(j), 0.5 * (planck(j) + planck(j + 1)));
            let (half, lower) = (t.sqrt(), 0.5 * (planck(j) + mid));
            out.middle[j] += out.up[j] * half + lower * (1.0 - half);
            out.up[j + 1] = out.up[j] * t + mid * (1.0 - t);
            out.lambda[j] += 0.5 * dplanck(j) * (1.0 - t);
            out.lambda[j + 1] += 0.5 * dplanck(j + 1) * (1.0 - t);
        }
        let above = (-self.depth[n]).exp();
        out.outgoing = out.up[n] * above + planck(n) * (1.0 - above);
        out.down[n] = planck(n) * (1.0 - above);
        out.lambda[n] += 2.0 * dplanck(n) * (1.0 - above);
        for j in (0..n).rev() {
            let (t, mid) = (through(j), 0.5 * (planck(j) + planck(j + 1)));
            let (half, upper) = (t.sqrt(), 0.5 * (mid + planck(j + 1)));
            out.middle[j] -= out.down[j + 1] * half + upper * (1.0 - half);
            out.down[j] = out.down[j + 1] * t + mid * (1.0 - t);
        }
    }
}

/// The grey column's levels, `σ = p / p0` from the ground up.
fn grey_sigma() -> Vec<f64> {
    (0..=GREY_LEVELS_PER_DECADE * GREY_DECADES)
        .map(|i| 10f64.powf(-(i as f64) / GREY_LEVELS_PER_DECADE as f64))
        .collect()
}

/// The grey column held at `surface_k`, the planet absorbing
/// `absorbed_w_m2` at the ground, started under `start` as the climate's
/// column is (the adiabat plus the excess in σ under the tropopause, the
/// profile above it), or without one at the skin of eq. 24,
/// `σT⁴ = F/2`; never under the adiabat.
fn grey_at(
    surface_k: f64,
    absorbed_w_m2: f64,
    start: Option<&UpperProfile>,
) -> Result<Held<Grey>, RceFailure> {
    grey_column(surface_k, absorbed_w_m2, start, ground_depth(), DEPTH_POWER)
}

/// [`grey_at`] with the ground's depth `Dτ0` and the power `n` of
/// `τ = τ0 (p/p0)^n` (Robinson & Catling 2012, eq. 6) given.
fn grey_column(
    surface_k: f64,
    absorbed_w_m2: f64,
    start: Option<&UpperProfile>,
    ground_depth: f64,
    power: f64,
) -> Result<Held<Grey>, RceFailure> {
    let sigma = grey_sigma();
    let levels = sigma.len() - 1;
    let pressure_bar: Vec<f64> = sigma.iter().map(|s| GREY_SURFACE_BAR * s).collect();
    let adiabat_k: Vec<f64> = sigma.iter().map(|s| surface_k * s.powf(BETA)).collect();
    let depth: Vec<f64> = sigma.iter().map(|s| ground_depth * s.powf(power)).collect();
    let skin = (absorbed_w_m2 / (2.0 * STEFAN_BOLTZMANN)).powf(0.25);
    let mut temperature_k: Vec<f64> = pressure_bar
        .iter()
        .zip(&adiabat_k)
        .map(|(&p, &a)| {
            let t = match start {
                Some(u) if u.reaches_tropopause(p, GREY_SURFACE_BAR) => u.at(p),
                Some(u) => a + u.excess_in_sigma(p, GREY_SURFACE_BAR),
                None => skin,
            };
            t.max(a)
        })
        .collect();
    temperature_k[0] = surface_k;
    Ok(Held {
        radiator: Grey {
            depth,
            temperature: temperature_k.clone(),
        },
        work: (),
        surface_k,
        pressure_bar,
        temperature_k,
        adiabat_k,
        heat_w_m2: vec![0.0; levels + 1],
    })
}

/// The grey column's surface temperature is Robinson & Catling's `T0`
/// within [`ACCURACY_K`], and its ground's block ends at their `τ_rc`
/// within one level.
#[test]
fn the_grey_column_finds_robinson_and_catlings_surface() {
    let (x, big_x) = (BOUNDARY_DEPTH, ground_depth());
    assert!(
        eq30(x, big_x).abs() < ROUNDING,
        "eq. 30: {}",
        eq30(x, big_x)
    );
    let absorbed = STEFAN_BOLTZMANN * EARTH_EQUILIBRIUM.0.powi(4);
    // Eq. 27 at the boundary.
    let expected = (absorbed / (2.0 * STEFAN_BOLTZMANN) * (1.0 + x) * big_x / x).powf(0.25);
    // The boundary's level, from σ = (τ_rc / τ0)^(1/n).
    let boundary = (big_x / x).log10() / DEPTH_POWER * GREY_LEVELS_PER_DECADE as f64;
    let root = free(
        absorbed,
        EARTH_EQUILIBRIUM.0,
        None,
        MAX_ITERATIONS,
        |t, start| grey_at(t, absorbed, start),
    )
    .expect("the grey column balances");
    let surface = root.equilibrium.surface.0;
    let top = root.settled.ground_top;
    println!(
        "grey: T0 {expected:.4} K, solved {surface:.4} K after {} evaluations ({} steps \
         last); τ_rc at level {boundary:.2}, ground's block to level {top}; D = {DIFFUSIVITY}, \
         τ0 = {:.4}",
        root.equilibrium.evaluations,
        root.settled.iterations,
        big_x / DIFFUSIVITY,
    );
    assert!(
        (surface - expected).abs() < ACCURACY_K,
        "{surface} K against {expected} K"
    );
    assert!(
        (top as f64 - boundary).abs() <= 1.0,
        "ground's block to level {top}, τ_rc at level {boundary}"
    );
    assert!(root.equilibrium.ground_convective);
}

/// Earth's column with its surface free closes Manabe & Strickler's
/// budgets: the ground's block balances (eq. 4) and every level above it
/// is radiative and balances alone (eq. 5b), none on the ground's adiabat
/// (the block reaches the highest such level, konrad's `contop`); energy
/// is conserved, `absorbed − OLR` being exactly the ground's block's
/// budget plus every other level's gain.
#[test]
fn earths_free_surface_closes_manabe_and_stricklers_budgets() {
    let absorbed = earths_absorbed();
    let root = earths_free_surface(EARTH_SURFACE_K, None, None).expect("Earth's surface balances");
    let e = &root.equilibrium;
    let s = &root.settled;
    let n = s.ground_w_m2;
    // The search's tolerance, as `free` sets it.
    let tolerance = (TOLERANCE_SHARE * absorbed.0).max(TOLERANCE_FLOOR_W_M2);
    let top = absorbed.0 - s.outgoing_w_m2;
    let above: f64 = s.gain_w_m2[s.ground_top + 1..].iter().sum();
    // Energy conservation: what the planet absorbs less what leaves the
    // top is what the ground's block and the levels above it keep.
    let identity = top - n - above;
    println!(
        "Earth: {:.3} K (resolved {:.4} K) after {} evaluations ({} steps last); \
         ground's block {:+.4} W/m² against {:.4}, to level {}; absorbed − OLR {:+.4} \
         W/m², the levels above {:+.4}, identity {:+.3e} W/m²",
        e.surface.0,
        e.surface_resolved_k,
        e.evaluations,
        s.iterations,
        n,
        tolerance,
        s.ground_top,
        top,
        above,
        identity,
    );
    assert!(n.abs() < tolerance, "ground's block: {} W/m²", n);
    assert!(
        identity.abs() < ROUNDING * absorbed.0,
        "absorbed − OLR − N − the levels above: {identity} W/m²"
    );
    for (i, &g) in s.gain_w_m2.iter().enumerate().skip(s.ground_top + 1) {
        assert!(
            s.temperature_k[i] > s.adiabat_k[i] + RADIATIVE_MARGIN_K,
            "level {i} on the adiabat over the ground's block"
        );
        assert!(g.abs() < s.tolerance_w_m2, "level {i}: {g} W/m²");
    }
    assert!(e.ground_convective, "Earth's ground convects");
}

/// The ground's block (Manabe & Strickler 1964, eq. 4: the convective
/// layer touching the ground) as the fit of Wiki study 83 § 9 finds it on
/// constructed virtual temperatures, `T_v` non-decreasing upward with the
/// ground pinned: convective when it holds a level of air, whatever lies
/// above it.
#[test]
fn the_grounds_block_is_convective_when_it_holds_air() {
    let ts = EARTH_SURFACE_K;
    let cases: [(&[f64], bool); 5] = [
        // On the adiabat to level 2, radiative above.
        (&[ts, ts, ts, ts + 1.0, ts + 2.0], true),
        // Radiative from the ground, levels 2 and 3 equal above it.
        (&[ts, ts + 1.0, ts + 2.0, ts + 2.0, ts + 3.0], false),
        // On the adiabat to level 1, levels 2 and 3 equal above it.
        (&[ts, ts, ts + 1.0, ts + 1.0, ts + 2.0], true),
        // Radiative everywhere.
        (&[ts, ts + 1.0, ts + 2.0, ts + 3.0], false),
        // A level colder in T_v than the one under it, both over the
        // ground's: they pool above the ground, not into its block.
        (&[ts, ts + 2.0, ts + 1.0, ts + 3.0], false),
    ];
    for (tv, expected) in cases {
        let (ends, values) = pav(tv, &vec![1.0; tv.len()], ts);
        assert_eq!(ends[0] > 0, expected, "{tv:?}: blocks to {ends:?}");
        assert!(values.windows(2).all(|v| v[1] > v[0]), "{values:?}");
    }
    // A level at the ground's value or under it joins the ground's block.
    assert_eq!(pav(&[ts, ts - 1.0, ts + 1.0], &[1.0; 3], ts).0, vec![1, 2]);
}

/// The ground's block reaches the highest level at or under the ground's
/// adiabat (konrad's `HardAdjustment`, `contop`, Kluft et al. 2019): every
/// level under it is set on the adiabat, a warmer radiative one too, so no
/// level over the block sits on the adiabat with energy counted nowhere
/// (Wiki study 83 § 17). Without such a level the block is the
/// virtual-temperature fit's (study 83 § 9) and the levels over it keep
/// their temperatures, even where their virtual temperatures fall upward.
#[test]
fn the_grounds_block_reaches_the_highest_floored_level() {
    let ts = EARTH_SURFACE_K;
    let held =
        grey_at(ts, STEFAN_BOLTZMANN * EARTH_EQUILIBRIUM.0.powi(4), None).expect("a grey column");
    let a = &held.adiabat_k;
    let weight = vec![1.0; a.len()];
    // Level 1 under its adiabat, level 2 on it: both join the ground's
    // block. Levels 3 and 4 over it, 4 colder in T_v than 3. Level 5 under
    // its adiabat over them: the block reaches it, levels 3 and 4 with it.
    let mut t: Vec<f64> = a.iter().map(|a| a + 3.0).collect();
    t[0] = ts;
    t[1] = a[1] - 1.0;
    t[2] = a[2];
    t[3] = a[3] + 2.0;
    t[4] = a[4] + 1.0;
    t[5] = a[5] - 1.0;
    let out = held.adjust(&t, &weight);
    assert_eq!(out[1..=5], a[1..=5], "the ground's block, to level 5");
    assert_eq!(out[6..], t[6..], "radiative");
    // Level 5 over its adiabat: the block ends at level 2.
    t[5] = a[5] + 1.0;
    let out = held.adjust(&t, &weight);
    assert_eq!(out[1..=2], a[1..=2], "the ground's block");
    assert_eq!(out[3..], t[3..], "over the ground's block");
}

/// Energy is conserved where the floor fed a convective run over a stable
/// layer (Wiki study 83 § 17, the 12 to 28 W/m² steps of `N`): on a deep
/// grey column whose light warms its lowest air, held at a surface whose
/// adiabat sits under that air but over the radiative equilibrium higher
/// up (Robinson & Catling 2012, eq. 24 over the heated levels,
/// `σT⁴ = (F/2)(1 + Dτ)`), every level above the ground's block is
/// radiative and balances alone (Manabe & Strickler 1964, eq. 5b), so
/// `absorbed − OLR` is the ground's block's budget `N` within their
/// summed tolerance, and the ground's block reaches over the heated
/// levels into that fall, on the adiabat. On main b1fd6b97, the block was
/// the ground alone and the floored run's gains were counted nowhere
/// (`absorbed − OLR` −27.30 W/m² against `N` +14.35 W/m²).
#[test]
fn a_floored_run_over_a_stable_layer_conserves_energy() {
    let absorbed = STEFAN_BOLTZMANN * EARTH_EQUILIBRIUM.0.powi(4);
    let sigma = grey_sigma();
    // Eq. 24 over the heated levels, and where it falls under the held
    // ground's adiabat.
    let radiative = |s: f64| {
        (absorbed / (2.0 * STEFAN_BOLTZMANN) * (1.0 + DEEP_DEPTH * s.powf(DEEP_POWER))).powf(0.25)
    };
    let base = sigma[HEATED_LEVELS];
    let surface = radiative(base) / base.powf(BETA) / (1.0 + HELD_UNDER);
    let under: Vec<usize> = (HEATED_LEVELS..sigma.len())
        .filter(|&i| radiative(sigma[i]) < surface * sigma[i].powf(BETA))
        .collect();
    assert!(
        !under.is_empty(),
        "the radiative equilibrium never falls under the adiabat"
    );
    let mut held =
        grey_column(surface, absorbed, None, DEEP_DEPTH, DEEP_POWER).expect("a grey column");
    // Definition: the light shared evenly by the heated levels.
    held.heat_w_m2[1..=HEATED_LEVELS].fill(absorbed / HEATED_LEVELS as f64);
    let s = held
        .settle(absorbed, MAX_ITERATIONS)
        .expect("the held column settles");
    let above: Vec<usize> = (s.ground_top + 1..s.gain_w_m2.len()).collect();
    let top = absorbed - s.outgoing_w_m2;
    assert!(
        s.ground_top > HEATED_LEVELS && s.ground_top >= under[0],
        "ground's block to level {}, the equilibrium under the adiabat from level {}",
        s.ground_top,
        under[0]
    );
    for i in 1..=s.ground_top {
        assert!(
            (s.temperature_k[i] - s.adiabat_k[i]).abs() <= RADIATIVE_MARGIN_K,
            "level {i} of the ground's block off the adiabat"
        );
    }
    for &i in &above {
        assert!(
            s.temperature_k[i] > s.adiabat_k[i] + RADIATIVE_MARGIN_K,
            "level {i} on the adiabat over the ground's block"
        );
        assert!(
            s.gain_w_m2[i].abs() < s.tolerance_w_m2,
            "level {i}: {} W/m²",
            s.gain_w_m2[i]
        );
    }
    assert!(
        (top - s.ground_w_m2).abs() < above.len() as f64 * s.tolerance_w_m2,
        "absorbed − OLR {top} W/m² against N {} W/m²",
        s.ground_w_m2
    );
}

/// A search that cannot reach its root fails rather than return the last
/// surface it tried. A transparent column (the grey one with no opacity)
/// settles at once and its ground's budget is `absorbed − σT_s⁴`: absorbing
/// a thousand times `σ·(255 K)⁴`, it balances at `1000^¼ × 255 K`, past the
/// [`SURFACE_EVALUATIONS`] steps of at most [`STEP_CAP_K`] from 255 K.
#[test]
fn a_search_past_its_reach_finds_no_root() {
    let absorbed = 1000.0 * STEFAN_BOLTZMANN * EARTH_EQUILIBRIUM.0.powi(4);
    let reach = EARTH_EQUILIBRIUM.0 + (SURFACE_EVALUATIONS - 1) as f64 * STEP_CAP_K;
    // Definition: 1000^(1/4), the root's ratio to the start.
    assert!(reach < 1000f64.powf(0.25) * EARTH_EQUILIBRIUM.0);
    let failure = free(
        absorbed,
        EARTH_EQUILIBRIUM.0,
        None,
        MAX_ITERATIONS,
        |t, start| {
            let mut held = grey_at(t, absorbed, start)?;
            held.radiator.depth.fill(0.0);
            Ok(held)
        },
    )
    .err();
    assert!(
        matches!(
            failure,
            Some(RceFailure::NoSurfaceRoot { evaluations, residual_w_m2 })
                if evaluations == SURFACE_EVALUATIONS && residual_w_m2 > 0.0
        ),
        "{failure:?}"
    );
}

/// A convective region over a stable layer, as #850's (its ground
/// radiative, a convective layer from about 1.8 to 1.0 bar over a stable
/// one, on the floor the ground's adiabat set, Wiki study 82 § 2 and
/// study 83 §§ 9 and 10), joins the ground's block: on the grey column, an
/// isothermal layer over the ground, a run of levels on the ground's dry
/// adiabat (eq. 7), isothermal again above. The block reaches the run's
/// top (konrad's `contop`, the user's decision of 2026-12-15, Wiki study
/// 83 § 17), so nothing is left cut off. Without the run, or with a run
/// on the adiabat continued from its own base, warmer than the ground's,
/// no level is on the adiabat.
#[test]
fn a_convective_layer_over_a_stable_one_joins_the_grounds_block() {
    let sigma = grey_sigma();
    let n = sigma.len() - 1;
    let ts = EARTH_SURFACE_K;
    let adiabat: Vec<f64> = sigma
        .iter()
        .map(|s| ts * (s / sigma[0]).powf(BETA))
        .collect();
    // The run: from the first third of the column to its middle.
    let (base, top) = (n / 3, n / 2);
    let mut fed = vec![ts; n + 1];
    fed[base..=top].copy_from_slice(&adiabat[base..=top]);
    let above = fed[top];
    fed[top + 1..].fill(above);
    assert_eq!(
        floored_top(&fed, &adiabat),
        top,
        "the block reaches the run"
    );
    let isothermal = vec![ts; n + 1];
    assert_eq!(
        floored_top(&isothermal, &adiabat),
        0,
        "nothing on the adiabat"
    );
    // The same run, on the adiabat continued from its base at the
    // isothermal layer's temperature: over the ground's.
    let mut warm = vec![ts; n + 1];
    for i in base..top {
        warm[i + 1] = warm[i] * (sigma[i + 1] / sigma[i]).powf(BETA);
    }
    let above = warm[top];
    warm[top + 1..].fill(above);
    assert_eq!(floored_top(&warm, &adiabat), 0, "the run over the adiabat");
}

/// A start whose top level is at or under the adiabat over warmer levels
/// (a profile the column was given, `previous`) does not settle until the
/// ground's block, which then reaches the top, is on the adiabat: the
/// fit runs before the solve may stop, whatever its start.
#[test]
fn a_held_solve_ends_with_its_block_on_the_adiabat() {
    let absorbed = STEFAN_BOLTZMANN * EARTH_EQUILIBRIUM.0.powi(4);
    let mut held = grey_at(EARTH_SURFACE_K, absorbed, None).expect("a grey column");
    let n = held.adiabat_k.len() - 1;
    // Definition: a start 5 K over the adiabat, its top level on it.
    for i in 1..n {
        held.set_temperature(i, held.adiabat_k[i] + 5.0);
    }
    held.set_temperature(n, held.adiabat_k[n]);
    let s = held
        .settle(absorbed, MAX_ITERATIONS)
        .expect("the held column settles");
    for i in 1..=s.ground_top {
        assert!(
            (s.temperature_k[i] - s.adiabat_k[i]).abs() <= RADIATIVE_MARGIN_K,
            "level {i} of the ground's block (to {}) off the adiabat: {} K against {} K",
            s.ground_top,
            s.temperature_k[i],
            s.adiabat_k[i]
        );
    }
}

/// Earth's equilibrium convects from its ground and does not pool its
/// mesosphere: from 5.2e-4 bar up, where the ground's adiabat has reached
/// CO₂'s frost line, the virtual surface temperature `T_s T / A` falls
/// upward through the mesosphere, the block the weighted fit of Wiki
/// study 83 § 9 found there, but only the ground's block is pooled (study
/// 83 § 12), and it ends in the troposphere.
#[test]
fn earths_mesosphere_is_not_pooled() {
    let root = earths_free_surface(EARTH_SURFACE_K, None, None).expect("Earth's surface balances");
    let e = &root.equilibrium;
    let s = &root.settled;
    let ts = e.surface.0;
    let gases = earth_upper_air(ts);
    let (pressure, adiabat) =
        column_temperatures(&gases, ts, 0.0, STANDARD_GRAVITY.0, Profile::CLIMATE).expect("an air");
    let t = &s.temperature_k;
    let tv: Vec<f64> = t.iter().zip(&adiabat).map(|(t, a)| ts * t / a).collect();
    // The levels over the ground's block whose virtual temperature falls
    // upward: the fit's spurious block.
    let falling: Vec<usize> = (s.ground_top + 1..t.len() - 1)
        .filter(|&i| tv[i + 1] < tv[i] - RADIATIVE_MARGIN_K)
        .collect();
    println!(
        "Earth: {ts:.3} K, ground's block to {:.3e} bar; T_v falls upward over {:?} bar",
        pressure[s.ground_top],
        falling
            .iter()
            .map(|&i| format!("{:.2e}", pressure[i]))
            .collect::<Vec<_>>(),
    );
    assert!(e.ground_convective, "Earth's ground convects");
    assert!(
        !falling.is_empty(),
        "the frost line's spurious block is there"
    );
}

/// Earth's column of the tests whose surface the search sets from
/// `first_guess` under `previous`, its water following the surface it
/// tries ([`earth_upper_air`]), or held at `held`'s.
fn earths_free_surface(
    first_guess: f64,
    held: Option<PartialPressures>,
    previous: Option<&UpperProfile>,
) -> Result<Root, RceFailure> {
    earths_grey_surface(first_guess, held, previous, 1.0)
}

/// [`earths_free_surface`] over a grey ground of `emissivity`.
fn earths_grey_surface(
    first_guess: f64,
    held: Option<PartialPressures>,
    previous: Option<&UpperProfile>,
    emissivity: f64,
) -> Result<Root, RceFailure> {
    let skin = skin_temperature(EARTH_EQUILIBRIUM);
    let heating = earth_heating(&earth_upper_air(EARTH_SURFACE_K), skin);
    solve_rce_free_with(
        |t: Kelvin| held.unwrap_or_else(|| earth_upper_air(t.0)),
        EARTH_OZONE_COLUMN,
        earths_absorbed(),
        Fraction::new(emissivity).expect("an emissivity"),
        Kelvin(first_guess),
        skin,
        STANDARD_GRAVITY,
        &heating,
        previous,
        Profile::CLIMATE,
        MAX_ITERATIONS,
    )
}

/// What Earth's planet absorbs in the tests: [`EARTH_Q`] under its
/// cloudy co-albedo.
fn earths_absorbed() -> WattPerSquareMetre {
    WattPerSquareMetre(EARTH_Q * EARTH_CO_ALBEDOS.0)
}

/// Definition: a first guess of Earth's surface over its root (about
/// 290.8 K), K, whose water at 77 % relative humidity
/// ([`crate::surface::RELATIVE_HUMIDITY`]) has its dew point, about
/// 291.7 K, over the root too.
const WARM_GUESS_K: f64 = 296.0;

/// The surface the search finds does not depend on its path (Wiki study 83
/// § 14, decision 2): from first guesses on either side of Earth's root,
/// each held solve started from the search's own start, the two roots
/// agree within what each resolves, from the skin's profile and under the
/// first search's settled profile (`previous`, as a pass after the first
/// starts). Started from the last evaluation's profile, a held solve
/// stopped in 0 to 3 steps on a budget off the one its own start gives,
/// and the two pairs ended 0.061 K apart against 0.020 K resolved, and
/// 0.029 K against 0.022 K.
#[test]
fn the_surface_found_does_not_depend_on_the_path() {
    let roots = [EARTH_SURFACE_K, WARM_GUESS_K].map(|guess| {
        earths_free_surface(guess, None, None)
            .expect("Earth's surface balances")
            .equilibrium
    });
    let [cold, warm] = &roots;
    println!(
        "Earth from {EARTH_SURFACE_K} K: {:.4} K (resolved {:.4} K, {} evaluations); \
         from {WARM_GUESS_K} K: {:.4} K (resolved {:.4} K, {} evaluations)",
        cold.surface.0,
        cold.surface_resolved_k,
        cold.evaluations,
        warm.surface.0,
        warm.surface_resolved_k,
        warm.evaluations,
    );
    // Under a settled profile, the start of a pass after the first.
    let settled = &cold.profile;
    let [cold_after, warm_after] = [EARTH_SURFACE_K, WARM_GUESS_K].map(|guess| {
        earths_free_surface(guess, None, Some(settled))
            .expect("Earth's surface balances")
            .equilibrium
    });
    println!(
        "under the first's profile, from {EARTH_SURFACE_K} K: {:.4} K (resolved {:.4} K, {} \
         evaluations); from {WARM_GUESS_K} K: {:.4} K (resolved {:.4} K, {} evaluations)",
        cold_after.surface.0,
        cold_after.surface_resolved_k,
        cold_after.evaluations,
        warm_after.surface.0,
        warm_after.surface_resolved_k,
        warm_after.evaluations,
    );
    for (a, b) in [(cold, warm), (&cold_after, &warm_after)] {
        assert!(a.surface.0 > EARTH_SURFACE_K && b.surface.0 < WARM_GUESS_K);
        assert!(
            (a.surface.0 - b.surface.0).abs() <= a.surface_resolved_k + b.surface_resolved_k,
            "{} K against {} K",
            a.surface.0,
            b.surface.0
        );
    }
}

/// The water follows the surface the search tries (Wiki study 83 § 14,
/// decision 1). Held at its first guess's, the column takes any surface
/// under that water's dew point as saturated (no cold trap; Kopparapu et
/// al. 2013): the ground's budget jumps there across zero, by 14 to
/// 15.5 W/m² on 20 to 160 levels a decade (Wiki study 83 § 14, the Earth
/// without O₂), 17.5 W/m² here at 20 levels (−1.7 to +15.8 W/m²), and the
/// search closes on that step, which it reports as unbalanced. Following
/// the surface, the search crosses that dew point and balances.
#[test]
fn a_search_whose_water_follows_the_surface_crosses_its_dew_point() {
    let held = earth_upper_air(WARM_GUESS_K);
    let tolerance = (TOLERANCE_SHARE * earths_absorbed().0).max(TOLERANCE_FLOOR_W_M2);
    let step = earths_free_surface(WARM_GUESS_K, Some(held), None).expect("a closed bracket");
    assert!(!step.equilibrium.balanced);
    assert!(step.settled.ground_w_m2.abs() >= tolerance);
    let root = earths_free_surface(WARM_GUESS_K, None, None).expect("Earth's surface balances");
    let surface = root.equilibrium.surface.0;
    println!(
        "Earth from {WARM_GUESS_K} K, its water held: a step of {:+.4} W/m² at {:.4} K; \
         following: {surface:.4} K, ground's block {:+.4} W/m² after {} evaluations",
        step.settled.ground_w_m2,
        step.equilibrium.surface.0,
        root.settled.ground_w_m2,
        root.equilibrium.evaluations,
    );
    assert!(root.equilibrium.balanced);
    assert!(root.settled.ground_w_m2.abs() < tolerance);
    // Under the held water's dew point: that water would saturate it.
    assert!(
        vapour_saturation_bar(surface) < held.h2o,
        "{surface} K, over the dew point"
    );
}

#[test]
fn a_grey_ground_warms_the_surface_less_than_a_bare_grey_body() {
    // Definitions: a grey ground emits less, so the surface that balances
    // is warmer; without air it would sit at `(absorbed / ε σ)^¼`, warmer
    // than a black one by `ε^(−¼)`, and the air's light sent back down,
    // which the grey ground reflects, makes up part of what it does not
    // emit, so the surface warms less (Kirchhoff's law, Wiki study 86).
    let e = crate::surface::N2_ICE_EMISSIVITY;
    let black = earths_free_surface(EARTH_SURFACE_K, None, None)
        .expect("Earth's surface balances")
        .equilibrium
        .surface
        .0;
    let grey = earths_grey_surface(EARTH_SURFACE_K, None, None, e)
        .expect("Earth's grey surface balances")
        .equilibrium
        .surface
        .0;
    let bare = black * e.powf(-0.25);
    println!("Earth: black {black:.3} K, grey (ε {e}) {grey:.3} K, bare grey body {bare:.3} K");
    assert!(
        grey > black,
        "a grey ground warms: {grey} against {black} K"
    );
    assert!(
        grey < bare,
        "less than a bare grey body: {grey} against {bare} K"
    );
}
