//! How old a surface is, by what last renewed it: the crater retention
//! ages of the Solar System's surfaces, and the laws that shorten a
//! stagnant lid's age under a liquid cycle, or over an ice crust
//! whatever the regime (#560). See
//! `docs/science/impact-craters.md` (Where it departs from the science).
//!
//! Ported from the tag `legacy-final` (`planet/surface_age.rs`,
//! `planet/interim.rs`, `atmosphere.rs`); the plate age is new (#957).

use crate::units::{Bar, Fraction, FractionOutOfRange, Gyr, WattPerSquareMetre};

/// Source: the mean age of the ocean crust, 64.2 Myr, from the global
/// age grid of Seton et al. 2020 (*Geochemistry, Geophysics,
/// Geosystems* 21, e2020GC009214, doi:10.1029/2020GC009214). The surface
/// age of a world with plates: its sea floor is most of its surface, and
/// its land's crater record is erased by erosion (complete only above
/// 6 km, as later papers report Hergarten & Kenkmann 2015, *EPSL* 425,
/// 187, doi:10.1016/j.epsl.2015.06.009). It replaces the legacy's
/// unsourced 0.2 to 0.6 Ga.
pub const PLATES_SURFACE_AGE: Gyr = Gyr(0.0642);

/// Source: the age of Venus's surface, from its craters, 0.3 to 0.8 Ga
/// (Strom, Schaber & Dawson 1994, *JGR* 99, 10899, about 0.3 Ga;
/// McKinnon et al. 1997, *Venus II*, about 0.75 Ga): the episodic
/// regime's, as the range's bounds.
pub const EPISODIC_SURFACE_AGE: [Gyr; 2] = [Gyr(0.3), Gyr(0.8)];

/// Source: the age of Io's surface, which shows no impact crater, so
/// that its volcanoes resurface it faster than craters form: younger
/// than about a million years (Johnson et al. 1979, *Nature* 280, 746,
/// doi:10.1038/280746a0:
/// resurfaced at a rate near 0.1 cm a year, the abstract of its NASA
/// technical report). The heat-pipe regime's, as the range's
/// bounds.
pub const HEAT_PIPE_SURFACE_AGE: [Gyr; 2] = [Gyr(0.0), Gyr(0.001)];

/// Calibration: the internal heat flux under which an ice lid
/// keeps half the surface age a rock lid would, with
/// [`ICE_LID_EXPONENT`] the steepness of the fall past it: the share
/// kept is `1 / (1 + (F / F½)^n)` ([`ice_lid_age_share`]). An ice shell
/// resurfaces (convection, diapirs, cryovolcanism) far more readily than
/// rock, and its conductive lid thins as `1 / F`. Fitted on the Galilean
/// moons, no source for the law itself: 10 mW/m² and 4 keep Callisto's
/// surface (5 to 6 mW/m² of radiogenic heat in the model) about 4 Ga old, saturated
/// with craters (Zahnle et al. 2003, doi:10.1016/S0019-1035(03)00048-4),
/// and put Europa's (29 mW/m² in the model, its tide by `ICY_K2_OVER_Q`
/// and its rock) at 64 Ma, within its 40 to
/// 90 Ma (Zahnle et al. 2003; Bierhaus et al. 2009, *Europa*, University
/// of Arizona Press). A rock lid keeps its age (Mars and Mercury, about
/// 20 mW/m², keep 4 Ga surfaces). These are model ages: the system draws
/// a lid's share of them (`system::planet::STAGNANT_AGE_SHARE`), as the
/// legacy's map did. Past the 35 mW/m² of the fit the law is an extrapolation, kept
/// on purpose (#1041): the hottest young ice worlds reach 250 to
/// 350 mW/m² and ages of decades to centuries, under Io's bound
/// ([`HEAT_PIPE_SURFACE_AGE`]) and craterless; such an age is the law's
/// arithmetic, not a resurfacing rate (#1046).
pub const ICE_LID_HALF_FLUX: WattPerSquareMetre = WattPerSquareMetre(0.010);

/// Calibration: the steepness of [`ICE_LID_HALF_FLUX`]'s law, fitted
/// with it on the Galilean moons.
pub const ICE_LID_EXPONENT: i32 = 4;

/// The share of a rock lid's surface age that an ice lid losing
/// `flux` keeps, `1 / (1 + (F / F½)^n)` ([`ICE_LID_HALF_FLUX`]).
///
/// # Errors
///
/// [`FractionOutOfRange`] with `flux` when it is NaN or infinite: a NaN
/// flux used to keep the whole age.
pub fn ice_lid_age_share(flux: WattPerSquareMetre) -> Result<Fraction, FractionOutOfRange> {
    if !flux.0.is_finite() {
        return Err(FractionOutOfRange(flux.0));
    }
    let share = 1.0 / (1.0 + (flux.0.max(0.0) / ICE_LID_HALF_FLUX.0).powi(ICE_LID_EXPONENT));
    Fraction::try_from(share)
}

/// Source: the age under which a liquid cycle (rain, rivers, seas)
/// leaves a surface, in air of ten times [`ERODING_PRESSURE`] or more:
/// the upper bound of Titan's crater retention age, 0.2 to 1 Ga (Neish &
/// Lorenz 2012, doi:10.1016/j.pss.2011.02.016). Titan keeps about 60
/// craters, as if its methane rain and its dunes buried the rest.
pub const LIQUID_CYCLE_RETENTION: Gyr = Gyr(1.0);

/// Calibration: the surface pressure under which a liquid cycle carves
/// and buries less, water's triple point (611.657 Pa, 0.006 bar,
/// [`crate::water::TRIPLE_POINT_PRESSURE`]) rounded up to 0.01 bar, under
/// which the legacy generator kept no liquid (`atmosphere.rs`,
/// `LIQUID_WATER_BAR`).
pub const ERODING_PRESSURE: Bar = Bar(0.01);

/// How far a liquid cycle in air of `pressure` has gone from no erosion
/// to Titan's: 0 at [`ERODING_PRESSURE`], 1 from ten times it up, linear
/// in the log of the pressure between. Calibration, no source for the
/// interpolation ([`liquid_cycle_age`]).
pub fn eroding_ramp(pressure: Bar) -> f64 {
    (pressure.0 / ERODING_PRESSURE.0).log10().clamp(0.0, 1.0)
}

/// The age of a surface renewed by a liquid cycle, in air of `pressure`
/// on a body `age` old, or `None` under [`ERODING_PRESSURE`]: which
/// liquids cycle is the caller's rule. Calibration, no source for the
/// interpolation: [`LIQUID_CYCLE_RETENTION`] from ten times
/// [`ERODING_PRESSURE`] up, rising along [`eroding_ramp`] to the body's
/// age at [`ERODING_PRESSURE`], so that the age is continuous in
/// pressure.
pub fn liquid_cycle_age(pressure: Bar, age: Gyr) -> Option<Gyr> {
    if pressure.0 < ERODING_PRESSURE.0 {
        return None;
    }
    let t = eroding_ramp(pressure);
    let ramp = (age.0 / LIQUID_CYCLE_RETENTION.0).max(1.0).powf(1.0 - t);
    Some(Gyr(age.0.min(LIQUID_CYCLE_RETENTION.0 * ramp)))
}

#[cfg(test)]
#[path = "surface_age_tests.rs"]
mod tests;
