//! Tier 3: the relief of hand-built worlds at 60 km cells, for what no
//! shared reference system matches: a wet Mars-like dichotomy and the
//! extreme gravities. Earth's hypsometry and Hurst exponent, Venus's
//! unimodality and the determinism are checked in tier 2 on the
//! reference planets (`crates/regression/tests/relief.rs`, #637). The
//! planetary values below are test inputs, not engine constants.

use science::constants::{EARTH_MEAN_RADIUS, STANDARD_GRAVITY};
use science::relief::crust::{MARS_CRUST, floating_height};
use science::relief::spectrum::{MAX_RELIEF_SCALE, relief_scale};
use science::units::{Metre, MetrePerSecondSquared};
use timeline::{PlanetState, Seed, TectonicRegime, Trace};
use world::Values;
use world::fixtures::{MARS_RADIUS, mars_relief_fixture as mars, relief_body as body};
use world::grid::Grid;
use world::relief::generate;

const SEEDS: [u64; 3] = [1, 2, 3];
const CELL: Metre = Metre(60e3);

/// Test input, not physics: a heavy rocky body, three standard gravities.
/// No source in the catalogue or the timeline bounds the gravity of rocky
/// planets; this is an input heavy enough that the relief scale shrinks
/// the land well below Earth's while the ridges, not scaled by gravity,
/// keep their swell.
const HEAVY_GRAVITY: f64 = 3.0;

/// Test input, not physics: a light rocky body, a fifth of standard
/// gravity, chosen below `STANDARD_GRAVITY / MAX_RELIEF_SCALE` (0.40 g) so
/// that the relief scale is at its cap, the tallest relief any gravity
/// gives (the test checks it is).
const LIGHT_GRAVITY: f64 = 0.2;

fn grid_of(state: &PlanetState) -> Grid {
    Grid::for_radius(Metre::from(*state.bulk.radius.value()), CELL)
}

fn heights(state: &PlanetState, seed: u64) -> (Grid, Vec<f32>) {
    let grid = grid_of(state);
    let field = generate(state, Seed::new(seed), &grid).unwrap().height;
    let Values::F32(h) = field.values else {
        panic!("heights are f32")
    };
    (grid, h)
}

/// Share of the area of the cells satisfying `inside` among those
/// satisfying `within`.
fn share(
    grid: &Grid,
    h: &[f32],
    within: impl Fn(f32) -> bool,
    inside: impl Fn(f32) -> bool,
) -> f64 {
    let (mut part, mut whole) = (0.0, 0.0);
    for (k, &v) in h.iter().enumerate() {
        if within(v) {
            let a = grid.area(k);
            whole += a;
            if inside(v) {
                part += a;
            }
        }
    }
    part / whole
}

fn extremes(h: &[f32]) -> (f32, f32) {
    h.iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)))
}

fn report(label: &str, seed: u64, line: &str) {
    eprintln!("{label} seed {seed}: {line}");
}

/// The height that splits a bimodal hypsometry: the lowest point of the
/// area-weighted histogram of `h` (100 m bins, smoothed over 700 m)
/// between its highest mode below and its highest mode above Otsu's
/// threshold (the cut that maximises the variance between the two
/// classes). It assumes no share, unlike a cut at a quantile.
fn hypsometric_col(grid: &Grid, h: &[f32]) -> f64 {
    const BIN: f64 = 100.0;
    let (lo, hi) = extremes(h);
    let n = (f64::from(hi - lo) / BIN).ceil() as usize + 1;
    let mut hist = vec![0.0; n];
    for (k, &v) in h.iter().enumerate() {
        hist[(f64::from(v - lo) / BIN) as usize] += grid.area(k);
    }
    let centre = |i: usize| f64::from(lo) + (i as f64 + 0.5) * BIN;
    let total: f64 = hist.iter().sum();
    let moment: f64 = hist.iter().enumerate().map(|(i, a)| a * centre(i)).sum();
    let (mut below, mut below_moment, mut best, mut otsu) = (0.0, 0.0, 0.0, 0);
    for (i, &a) in hist.iter().enumerate() {
        below += a;
        below_moment += a * centre(i);
        let above = total - below;
        if below <= 0.0 || above <= 0.0 {
            continue;
        }
        let gap = below_moment / below - (moment - below_moment) / above;
        let variance = below * above * gap * gap;
        if variance > best {
            (best, otsu) = (variance, i);
        }
    }
    let smooth: Vec<f64> = (0..n)
        .map(|i| {
            let (a, b) = (i.saturating_sub(3), (i + 4).min(n));
            hist[a..b].iter().sum::<f64>() / (b - a) as f64
        })
        .collect();
    let mode = |r: std::ops::RangeInclusive<usize>| {
        r.max_by(|&a, &b| smooth[a].total_cmp(&smooth[b]))
            .expect("a non-empty range")
    };
    let (low, high) = (mode(0..=otsu), mode(otsu..=n - 1));
    centre(
        (low..=high)
            .min_by(|&a, &b| smooth[a].total_cmp(&smooth[b]))
            .expect("a non-empty range"),
    )
}

#[test]
#[ignore = "heavy: world at 60 km"]
fn mars_like_keeps_its_highland_share() {
    // Mars's southern highlands cover 0.58 of the surface, one less the
    // 0.42 of the northern lowlands (Marinova, Aharonson & Asphaug 2008,
    // doi:10.1038/nature07070); the legacy test accepted 0.55-0.61
    // (generation.rs:3436). The share is counted by height, as the
    // sources count it, not by crust province: the province covers 0.58
    // by construction, so only the heights test that the dichotomy shows.
    // The world is wet (the crust step only exists with liquid, #843); the
    // cut is the col of its bimodal hypsometry ([`hypsometric_col`]).
    let mut failures = Vec::new();
    for seed in SEEDS {
        let mut trace = Trace::new();
        let (grid, h) = heights(&mars(&mut trace, Some(0.3)), seed);
        let col = hypsometric_col(&grid, &h);
        let highland = share(&grid, &h, |_| true, |v| f64::from(v) > col);
        let step = floating_height(&MARS_CRUST, MARS_CRUST.continental_thickness).0;
        report(
            "mars",
            seed,
            &format!("highland {highland:.3} above the col at {col:.0} m (step {step:.0} m)"),
        );
        if !(0.55..=0.61).contains(&highland) {
            failures.push(format!("seed {seed}: {highland:.3}"));
        }
    }
    assert!(
        failures.is_empty(),
        "highland share outside 0.55-0.61: {failures:?}"
    );
}

/// Mean Haar fluctuation, in metres, of the north-south profiles of `h`
/// at each lag (in samples): the study's method
/// (`scripts/etopo_haar_split.py`), the absolute difference of the means
/// of the two halves of every window, averaged over windows and
/// meridians.
fn haar(grid: &Grid, h: &[f32], step: f64, lags: &[usize]) -> Vec<f64> {
    let samples = (std::f64::consts::PI / step).floor() as usize;
    let meridians = 180;
    let mut sum = vec![0.0; lags.len()];
    let mut count = vec![0usize; lags.len()];
    for m in 0..meridians {
        let lon = std::f64::consts::TAU * f64::from(m) / f64::from(meridians);
        let mut cumulative = vec![0.0f64];
        for s in 0..samples {
            let lat = -std::f64::consts::FRAC_PI_2 + (s as f64 + 0.5) * step;
            let p = [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()];
            let v = f64::from(h[grid.index_of(p)]);
            cumulative.push(cumulative[s] + v);
        }
        for (i, &lag) in lags.iter().enumerate() {
            let half = lag / 2;
            for a in 0..=samples - lag {
                let first = cumulative[a + half] - cumulative[a];
                let second = cumulative[a + lag] - cumulative[a + half];
                sum[i] += ((second - first) / half as f64).abs();
                count[i] += 1;
            }
        }
    }
    sum.iter().zip(&count).map(|(s, &c)| s / c as f64).collect()
}

/// The Hurst exponent of the field of `state`, and the fluctuations it
/// comes from.
fn hurst(state: &PlanetState, seed: u64) -> (f64, Vec<f64>) {
    let radius = Metre::from(*state.bulk.radius.value());
    let (grid, h) = heights(state, seed);
    // Lags of 4 to 32 samples, 240 to 1920 km: above the 4 cells under
    // which a 60 km grid does not resolve its own structure, below the
    // scales where the finite sphere bends the profiles.
    let step = CELL.0 / radius.0;
    let lags = [4usize, 8, 16, 32];
    let f = haar(&grid, &h, step, &lags);
    // Least-squares slope of log fluctuation against log lag.
    let x: Vec<f64> = lags.iter().map(|&l| (l as f64).ln()).collect();
    let y: Vec<f64> = f.iter().map(|v| v.ln()).collect();
    let n = x.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let slope = x
        .iter()
        .zip(&y)
        .map(|(a, b)| (a - mx) * (b - my))
        .sum::<f64>()
        / x.iter().map(|a| (a - mx).powi(2)).sum::<f64>();
    (slope, f)
}

#[test]
#[ignore = "heavy: world at 60 km"]
fn mars_like_keeps_its_hurst_exponent() {
    // Landais, Schmidt & Lovejoy 2019 (Icarus 319,
    // doi:10.1016/j.icarus.2018.07.005), Table 2: H above about 10 km is
    // 0.53 on Mars, within 0.08 (the tolerance tier 2 gives Earth's
    // 0.479, `crates/regression/tests/relief.rs`). Measured on the wet
    // Mars-like world: the dichotomy, which sets the large-scale
    // fluctuation, only exists with liquid (#843),
    // and the heights under the sea count as those above it. Earth's
    // 0.479 is asserted in tier 2 on the reference planets (#637).
    let mut failures = Vec::new();
    for seed in SEEDS {
        let mut trace = Trace::new();
        let (m, mf) = hurst(&mars(&mut trace, Some(0.3)), seed);
        report("mars H", seed, &format!("{m:.3}, Haar {mf:.0?} m"));
        if (m - 0.53).abs() > 0.08 {
            failures.push(format!("seed {seed}: {m:.3}"));
        }
    }
    assert!(
        failures.is_empty(),
        "Mars H outside 0.53 +- 0.08: {failures:?}"
    );
}

#[test]
#[ignore = "heavy: world at 60 km"]
fn relief_never_saturates() {
    // Earth-like at HEAVY_GRAVITY and Mars-like at LIGHT_GRAVITY (test
    // inputs, multiples of the standard gravity): every height stays within
    // the +-25 km of the storage range. The reference planets' gravities
    // are checked in tier 2 (#637); none reaches these.
    let light_gravity = MetrePerSecondSquared(LIGHT_GRAVITY * STANDARD_GRAVITY.0);
    assert_eq!(relief_scale(light_gravity), MAX_RELIEF_SCALE);
    let mut failures = Vec::new();
    for seed in SEEDS {
        let mut trace = Trace::new();
        let heavy = body(
            &mut trace,
            TectonicRegime::Plates,
            EARTH_MEAN_RADIUS,
            HEAVY_GRAVITY * STANDARD_GRAVITY.0,
            Some(0.71),
        );
        let light = body(
            &mut trace,
            TectonicRegime::Stagnant,
            MARS_RADIUS,
            light_gravity.0,
            None,
        );
        for (label, state) in [("earth 3 g", heavy), ("mars 0.2 g", light)] {
            let (_, h) = heights(&state, seed);
            let (min, max) = extremes(&h);
            report(label, seed, &format!("min {min:.0}, max {max:.0}"));
            if min < -25_000.0 || max > 25_000.0 {
                failures.push(format!("{label} seed {seed}: {min} .. {max}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
