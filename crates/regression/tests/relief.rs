//! The relief of the shared reference systems' planets with a surface,
//! laid by `world::relief::generate` on a 60 km grid, measured against
//! the published statistics of Earth and Venus (#637; the censuses moved
//! here from `crates/world/tests/relief_heavy.rs`, tier 3).
//!
//! One test, several named checks: nextest runs each test in its own
//! process, and every process that calls `regression::references()` draws
//! and models the eight systems again. The reliefs are laid once and
//! shared by the checks; each check panics with its own name.
//!
//! The planets are the references' own, so a check applies only where a
//! reference matches the published analogue: Earth's statistics on the
//! wet plate-tectonics planets, Venus's on the dry, solid, episodic
//! ones. What has no analogue among the references (a wet Mars-like dichotomy, gravities
//! of 0.2 and 3 g) stays in tier 3.

use regression::{Reference, references};
use science::relief::spectrum::relief_scale;
use science::surface::LAVA_TEMPERATURE;
use science::units::{Metre, MetrePerSecondSquared};
use timeline::{BodyState, Designation, PlanetState, Seed, TectonicRegime};
use world::Grid;
use world::Values;
use world::relief::generate;
use world::stats::area_mean;

/// Definition: the census grid's cell size, the one of the tier-3
/// censuses it replaces; the Haar lags below are counted in these cells.
/// The test takes about 30 s in a debug build (the references, every
/// reference relief, and the determinism's two more plate reliefs).
const CELL: Metre = Metre(60e3);

/// Definition: the storage range of a height field, ±25 km
/// (`relief_heavy.rs`, `relief_never_saturates`).
const STORAGE_RANGE_M: f32 = 25_000.0;

/// Source: Venus's equatorial surface gravity, 8.87 m/s^2 (NASA Venus
/// Fact Sheet, <https://nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html>),
/// as `world::fixtures`.
const VENUS_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(8.87);

/// One reference planet with a surface and its relief.
struct Laid {
    body: Designation,
    seed: Seed,
    state: &'static PlanetState,
    grid: Grid,
    heights: Vec<f32>,
    /// `relief.sea`: 1 on the connected sea.
    sea: Vec<u8>,
}

impl Laid {
    fn regime(&self) -> TectonicRegime {
        *self.state.surface.as_ref().unwrap().regime.value()
    }

    /// The share of the surface under liquid, `None` without a sea.
    fn ocean_share(&self) -> Option<f64> {
        let liquid = self.state.surface.as_ref()?.liquid.as_ref()?;
        Some(liquid.ocean_share.value().get()).filter(|&share| share > 0.0)
    }

    /// No liquid at all: one case of the relief's dry path
    /// (`DRY_PLAINS`), which `world::relief` takes without a share of
    /// liquid water (#846).
    fn dry(&self) -> bool {
        self.state.surface.as_ref().unwrap().liquid.is_none()
    }

    /// A solid surface: colder than [`LAVA_TEMPERATURE`], the edge of a
    /// magma pool.
    fn solid(&self) -> bool {
        let surface = self.state.surface.as_ref().unwrap();
        *surface.climate.surface_temperature.value() < LAVA_TEMPERATURE
    }

    fn gravity(&self) -> MetrePerSecondSquared {
        *self.state.bulk.surface_gravity.value()
    }
}

fn heights(state: &PlanetState, seed: Seed, grid: &Grid) -> Vec<f32> {
    let Values::F32(heights) = generate(state, seed, grid).unwrap().height.values else {
        panic!("heights are f32")
    };
    heights
}

/// Every planet with a surface of every reference, its relief laid with
/// its body seed, as `map-generator world` does.
fn laid() -> Vec<Laid> {
    references()
        .iter()
        .flat_map(Reference::planet_timelines)
        .filter_map(|timeline| {
            let BodyState::Planet(state) = timeline.keyframes[0].state() else {
                return None;
            };
            state.surface.as_ref()?;
            let grid = Grid::for_radius(Metre::from(*state.bulk.radius.value()), CELL);
            let relief = generate(state, timeline.seed, &grid).unwrap();
            let (Values::F32(heights), Values::U8(sea)) = (relief.height.values, relief.sea.values)
            else {
                panic!("heights are f32, the sea mask u8")
            };
            Some(Laid {
                body: timeline.body,
                seed: timeline.seed,
                state,
                heights,
                sea,
                grid,
            })
        })
        .collect()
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

fn report(planet: &Laid, line: &str) {
    eprintln!("{} ({:?}): {line}", planet.body, planet.regime());
}

/// Venus's analogues: dry, solid and episodic, as Venus is.
fn venus_like(planets: &[Laid]) -> impl Iterator<Item = &Laid> {
    planets
        .iter()
        .filter(|p| p.regime() == TectonicRegime::Episodic && p.dry() && p.solid())
}

/// Earth's analogues: plate tectonics under a sea, as Earth is.
fn wet_plates(planets: &[Laid]) -> impl Iterator<Item = &Laid> {
    planets
        .iter()
        .filter(|p| p.regime() == TectonicRegime::Plates && p.ocean_share().is_some())
}

#[test]
fn the_reference_reliefs() {
    let planets = laid();
    there_are_reliefs_to_measure(&planets);
    wet_plate_worlds_have_earths_hypsometry(&planets);
    venus_like_worlds_are_unimodal(&planets);
    wet_plate_worlds_have_earths_hurst_exponent(&planets);
    reliefs_never_saturate(&planets);
    same_seed_same_relief(&planets);
}

/// Guards the checks below against passing on nothing: the references
/// hold a wet plate-tectonics planet (reference 7's `earth-like`) and a
/// dry, solid, episodic one (reference 5's rocky b, 822 K). The other
/// dry episodic references (the runaways and the steam world of
/// references 6 and 8) are over [`LAVA_TEMPERATURE`]: molten, not Venus
/// analogues.
fn there_are_reliefs_to_measure(planets: &[Laid]) {
    let (earths, venuses) = (wet_plates(planets).count(), venus_like(planets).count());
    assert!(
        earths >= 1 && venuses >= 1,
        "there_are_reliefs_to_measure: {earths} wet plate worlds, {venuses} Venus analogues"
    );
}

/// Earth's bounds hold for an Earth analogue: a reference far from
/// Earth's ocean share or gravity would need bounds of its own.
fn wet_plate_worlds_have_earths_hypsometry(planets: &[Laid]) {
    // ETOPO 2022 (NOAA NCEI, doi:10.25921/fd45-gt74), as the legacy test
    // (generation.rs:3202). Asserted: the connected sea covers the
    // planet's ocean share (#773), and over 70 % of the sea floor is
    // deeper than 1 km. The 70 % floor is deliberately loose: it is the legacy's
    // bound, set to catch a sea floor left shallow (the legacy's old
    // ramp), not a fit to ETOPO's share. The share depends on the deep
    // floor's depth, which W2 does not model yet (#317); a tighter bound
    // would pin the code's current output rather than a source.
    // The other published shares are printed, not asserted, because W2
    // lacks the process that sets them (docs/science/mountains-and-gravity.md,
    // "Where it departs"):
    // - land under 500 m (45-75 %), above 2 km (4-15 %) and above 4 km
    //   (0.5-4 %): this is W2's relief alone, before the erosion pass of
    //   world::build, which moves them only part of the way
    //   (docs/science/erosion.md, "In the app", #635);
    // - sea floor deeper than 6 km (under 3 %): no sea-floor age-depth law
    //   for the deep floor (#317).
    let mut failures = Vec::new();
    for planet in wet_plates(planets) {
        let (grid, h) = (&planet.grid, &planet.heights);
        let ocean = planet.ocean_share().unwrap();
        let land = |v: f32| v > 0.0;
        let sea = |v: f32| v <= 0.0;
        let area = |k: usize| grid.area(k);
        let whole: f64 = (0..h.len()).map(area).sum();
        let wet: f64 = (0..h.len()).filter(|&k| planet.sea[k] == 1).map(area).sum();
        let covered = wet / whole;
        let low = share(grid, h, land, |v| v < 500.0);
        let high = share(grid, h, land, |v| v > 2000.0);
        let top = share(grid, h, land, |v| v > 4000.0);
        let trench = share(grid, h, sea, |v| v < -6000.0);
        let deep = share(grid, h, sea, |v| v < -1000.0);
        let (min, max) = extremes(h);
        report(
            planet,
            &format!(
                "ocean {ocean:.3}, sea {covered:.3}, <500m {low:.3}, >2km {high:.3}, \
                 >4km {top:.3}, sea >6km {trench:.4}, sea >1km {deep:.3}, \
                 min {min:.0}, max {max:.0}"
            ),
        );
        if (covered - ocean).abs() >= 0.01 {
            failures.push(format!(
                "{}: sea {covered} against ocean {ocean}",
                planet.body
            ));
        }
        if deep <= 0.70 {
            failures.push(format!(
                "{}: sea floor deeper than 1 km {deep}",
                planet.body
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "wet_plate_worlds_have_earths_hypsometry: {failures:?}"
    );
}

fn venus_like_worlds_are_unimodal(planets: &[Laid]) {
    // Ford & Pettengill 1992 (JGR 97 E8, doi:10.1029/92JE01085): 80 % of
    // the surface of Venus, a dry, solid world with episodic resurfacing,
    // lies within 1 km of the mean radius. The band is Venus's 1 km at
    // Venus's gravity, scaled to the planet's by the relief scale (relief
    // stands as 1/g, Weisskopf 1975, `science::relief::spectrum`), as the
    // dry plains are; unscaled, a light planet would fail and a heavy one
    // pass for their gravity alone. The bound is deliberately loose, a
    // floor at the published share and not a band around it: W2 draws
    // Venus's plains (DRY_PLAINS, calibrated on this share) but not its
    // tesserae and rises, so a world may be flatter than Venus, and a band
    // fitted to its output would pin the code rather than the source.
    // Stagnant and heat-pipe worlds, and molten ones, are not Venus
    // analogues and are left out.
    let mut failures = Vec::new();
    for planet in venus_like(planets) {
        let (grid, h) = (&planet.grid, &planet.heights);
        let band = 1000.0 * relief_scale(planet.gravity()) / relief_scale(VENUS_GRAVITY);
        let mean = area_mean(grid, h);
        let near = share(grid, h, |_| true, |v| f64::from((v - mean).abs()) < band);
        let (min, max) = extremes(h);
        report(
            planet,
            &format!(
                "g {:.2} m/s², within {band:.0} m {near:.3}, min {min:.0}, max {max:.0}",
                planet.gravity().0
            ),
        );
        if near < 0.8 {
            failures.push(format!("{}: within {band:.0} m {near}", planet.body));
        }
    }
    assert!(
        failures.is_empty(),
        "venus_like_worlds_are_unimodal: {failures:?}"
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

/// The Hurst exponent of `planet`'s relief, and the fluctuations it comes
/// from.
fn hurst(planet: &Laid) -> (f64, Vec<f64>) {
    let radius = Metre::from(*planet.state.bulk.radius.value());
    // Lags of 4 to 32 samples, 240 to 1920 km: above the 4 cells under
    // which a 60 km grid does not resolve its own structure, below the
    // scales where the finite sphere bends the profiles.
    let step = CELL.0 / radius.0;
    let lags = [4usize, 8, 16, 32];
    let f = haar(&planet.grid, &planet.heights, step, &lags);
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

fn wet_plate_worlds_have_earths_hurst_exponent(planets: &[Laid]) {
    // Landais, Schmidt & Lovejoy 2019 (Icarus 319,
    // doi:10.1016/j.icarus.2018.07.005), Table 2: H above about 10 km is
    // 0.479 on Earth. Asserted within 0.08, deliberately loose: one seed
    // of a 60 km world measures H over only four lags, so the estimate
    // scatters. Mars's 0.53 is asserted in tier 3 on a wet Mars-like
    // world (`crates/world/tests/relief_heavy.rs`): no reference is a
    // Mars analogue.
    let mut failures = Vec::new();
    for planet in wet_plates(planets) {
        let (h, f) = hurst(planet);
        report(planet, &format!("H {h:.3}, Haar {f:.0?} m"));
        if (h - 0.479).abs() > 0.08 {
            failures.push(format!("{}: H {h}", planet.body));
        }
    }
    assert!(
        failures.is_empty(),
        "wet_plate_worlds_have_earths_hurst_exponent: {failures:?}"
    );
}

/// Every height of every reference relief fits the storage range. The
/// extreme gravities (0.2 and 3 g), which no reference has, stay in
/// tier 3.
fn reliefs_never_saturate(planets: &[Laid]) {
    let failures: Vec<String> = planets
        .iter()
        .filter_map(|planet| {
            let (min, max) = extremes(&planet.heights);
            (min < -STORAGE_RANGE_M || max > STORAGE_RANGE_M)
                .then(|| format!("{}: {min} .. {max}", planet.body))
        })
        .collect();
    assert!(failures.is_empty(), "reliefs_never_saturate: {failures:?}");
}

/// The relief of the wet plate-tectonics planets (the costliest path:
/// plates, orogens, arcs), laid again with the same seed, is the same;
/// with another seed, it differs.
fn same_seed_same_relief(planets: &[Laid]) {
    for planet in wet_plates(planets) {
        let again = heights(planet.state, planet.seed, &planet.grid);
        assert!(
            again == planet.heights,
            "same_seed_same_relief: {} differs with the same seed",
            planet.body
        );
        let other = heights(planet.state, planet.seed.derive("other"), &planet.grid);
        assert!(
            other != planet.heights,
            "same_seed_same_relief: {} is the same with another seed",
            planet.body
        );
    }
}
