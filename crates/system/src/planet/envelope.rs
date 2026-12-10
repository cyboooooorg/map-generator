//! The primordial hydrogen-helium envelope of a planet, by mass regime.
//!
//! One uniform number per draw whatever the regime, so the stream never
//! depends on it. The regimes follow `draw-bounds.md` section 4 of the
//! planet model 2a studies: none below 0.1 M_E, Lammer et al. 2014's
//! nebula-captured envelopes up to 5 M_E, mini-Neptunes up to 10 M_E, ice
//! giants up to 30 M_E (moved from 20 by #1108, Wiki study 64), and from there a gas giant's heavy-element mass,
//! the envelope being the rest. The draw is the envelope before any loss
//! after the disc disperses.
//!
//! The heavy-element mass is capped by the highest core of the giant
//! tables, 100 M_E: from about 17.4 M_J, where the fit's two-sigma band
//! lies wholly above it, a giant's heavy-element mass is 100 M_E.

use super::interior::InteriorError;
use crate::random::uniform;
use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use science::envelope::{HIGHEST_TABULATED, LAMMER_2014, lammer_bounds};
use science::giants::{GAS_GIANT_MIN_MASS, HEAVY_MASS_SPREAD, core_bounds, heavy_mass_fit};
use science::units::EarthMass;
use timeline::Seed;

/// Calibration: 0.1 M_E, the lowest mass Lammer et al. 2014
/// (arXiv:1401.2765, abstract) model with a captured envelope; below it
/// no envelope is drawn. Searched: a measured or modelled threshold below
/// which no hydrogen is captured; none found, only Stoekl et al. 2015
/// (arXiv:1505.06859) saying that near Mars's mass the atmosphere changes
/// fast (`draw-bounds.md` section 4a, "Mass below which no envelope is
/// kept").
pub(crate) const NO_ENVELOPE_BELOW: f64 = 0.1;

/// Source: Lopez & Fortney 2014 (ApJ 792, 1, arXiv:1311.0329) p. 8: "there
/// is a fundamental change in the relationship around ~10 M_earth", above
/// which the envelope fraction rises steadily toward the gas giants. The
/// upper edge of the mini-Neptune regime (`draw-bounds.md` section 4b).
pub(crate) const MINI_NEPTUNE_MAX_MASS: f64 = 10.0;

/// Source: Helled et al. 2011, "Interior Models of Uranus and Neptune"
/// (arXiv:1010.5546) p. 8: hydrogen and helium are 9 % to 25 % of
/// Uranus's and Neptune's masses (derived in `draw-bounds.md` section 4c);
/// 0.09 is the lowest. The lower bound of the ice giants' uniform draw,
/// 10 to 30 M_E: Lopez & Fortney 2014 § 4 put the Neptunes of 10 to
/// 50 M_E at 10 to 30 % of gas (GJ 436 b 12 %, HAT-P-11 b 15 %; Wiki
/// study 64, § 5).
const ICE_GIANT_ENVELOPE_MIN: f64 = 0.09;

/// Calibration: the heavy-element mass is drawn within two sigma of the
/// fit, a factor `1.82^2` either side. The paper gives the 1-sigma scatter
/// and no extremes. Searched: a published range of heavy-element masses
/// per planet mass; none found (`draw-bounds.md` section 4d and
/// Decisions, 2). Where the band's low end exceeds the highest tabulated
/// core (100 M_E, from about 17.4 M_J, where `57.9 (M/M_J)^0.61 / 1.82^2`
/// reaches 100), the heavy-element mass is that core, both ends of the
/// draw: the giant tables have no heavier core, and the draw never fails
/// inside the fit's range (up to 20 M_J).
const HEAVY_MASS_SIGMAS: i32 = 2;

/// What the envelope draw returns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EnvelopeDraw {
    /// Envelope mass fraction of the whole planet.
    pub fraction: f64,
    /// Total heavy-element mass of a gas giant (`None` below
    /// [`GAS_GIANT_MIN_MASS`]).
    pub heavy_mass: Option<EarthMass>,
}

/// The primordial envelope of a planet of `mass`, one uniform number from
/// `seed` in every regime. An asked archetype's `floor` raises the low end
/// of the two log-uniform regimes (never above their high end), so the
/// same seed still gives the same quantile.
///
/// - below 0.1 M_E: none;
/// - 0.1 to 5 M_E: log-uniform between Lammer et al. 2014's minimum and
///   maximum, each interpolated log-linearly in mass between the grid
///   masses, the maximum capped at the edge of the Lopez & Fortney 2014
///   tables (0.20);
/// - 5 to 10 M_E: log-uniform from the 5 M_E minimum to 0.20;
/// - 10 to 30 M_E: uniform from 0.09 to 0.20;
/// - from 30 M_E: heavy-element mass log-uniform within a factor `1.82^2`
///   of Thorngren et al. 2016's fit, inside the cores the giant tables
///   cover (the highest core when the band lies above it); the envelope
///   is `1 - Mz / M`.
pub(crate) fn envelope_fraction(
    seed: Seed,
    mass: EarthMass,
    floor: Option<f64>,
) -> Result<EnvelopeDraw, InteriorError> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed.get());
    let u = uniform(&mut rng);
    let m = mass.0;
    let cap = HIGHEST_TABULATED.get();
    let last = LAMMER_2014[LAMMER_2014.len() - 1];
    let raised = |low: f64, high: f64| floor.map_or(low, |f| low.max(f).min(high));
    let fraction = if m < NO_ENVELOPE_BELOW {
        0.0
    } else if m < last.0 {
        let (low, high) = lammer_bounds(m)
            .expect("the mass lies inside Lammer's grid, from NO_ENVELOPE_BELOW to its last row");
        let high = high.min(cap);
        log_uniform(u, raised(low, high), high)
    } else if m < MINI_NEPTUNE_MAX_MASS {
        log_uniform(u, raised(last.1, cap), cap)
    } else if m < GAS_GIANT_MIN_MASS.0 {
        ICE_GIANT_ENVELOPE_MIN + (cap - ICE_GIANT_ENVELOPE_MIN) * u
    } else {
        let heavy = heavy_mass(u, mass)?;
        return Ok(EnvelopeDraw {
            fraction: 1.0 - heavy.0 / m,
            heavy_mass: Some(heavy),
        });
    };
    Ok(EnvelopeDraw {
        fraction,
        heavy_mass: None,
    })
}

/// A log-uniform number from `low` to `high` for the uniform `u`.
fn log_uniform(u: f64, low: f64, high: f64) -> f64 {
    (low.ln() + (high / low).ln() * u).exp()
}

/// A gas giant's heavy-element mass: log-uniform within
/// `HEAVY_MASS_SPREAD^HEAVY_MASS_SIGMAS` of Thorngren et al. 2016's fit,
/// intersected with the cores of the giant tables; the highest core when
/// the band's low end lies above it (see [`HEAVY_MASS_SIGMAS`]).
fn heavy_mass(u: f64, mass: EarthMass) -> Result<EarthMass, InteriorError> {
    let (core_low, core_high) = core_bounds(mass).ok_or(InteriorError::NoHeavyMassRange(mass.0))?;
    let fit = heavy_mass_fit(mass).0;
    let band = HEAVY_MASS_SPREAD.powi(HEAVY_MASS_SIGMAS);
    let ceiling = core_high.0.min(mass.0);
    if fit / band >= ceiling {
        return Ok(EarthMass(ceiling));
    }
    let low = (fit / band).max(core_low.0);
    let high = (fit * band).min(ceiling);
    if low >= high {
        return Err(InteriorError::NoHeavyMassRange(mass.0));
    }
    Ok(EarthMass(log_uniform(u, low, high)))
}
