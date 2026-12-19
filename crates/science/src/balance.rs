//! The radiative balance of one column: the surface temperature at which
//! the outgoing longwave radiation of a radiative-convective column
//! ([`crate::radiation::column`]) carries away what the surface absorbs,
//! the root finders that solve it, the moist plateau of a saturated
//! column (the Simpson-Nakajima limit), and the Bond albedo under which
//! a water runaway absorbs that plateau at its star's runaway limit.
//!
//! The balance of one column is a law: radiative-convective equilibrium
//! (Manabe & Wetherald 1967; Pierrehumbert 2010, *Principles of Planetary
//! Climate*, ch. 4). The solver that settles a body on it (its albedo,
//! its condensing air, its thermostat and its branches) lives in
//! `system::climate`.
//!
//! Ported from the tag `legacy-final` (`planet/climate.rs` l.291-297
//! `absorbed_w_m2`, l.339-394 `solve` and `bracket`, l.396-472 the moist
//! plateau, l.475-560 the runaway albedo, l.624-697 `moist_plateau_of`
//! and `surface_temperature_k`), with the values of study
//! [25](https://github.com/cyboooooorg/map-generator/wiki/25-climate-solver-audit);
//! see `docs/science/planet-atmospheres.md`, "The climate solver of the
//! rewrite (study 25)".

use crate::constants::{EARTH_DRY_AIR_WEIGHT, STANDARD_GRAVITY, STEFAN_BOLTZMANN};
use crate::habitable::runaway_flux;
use crate::life::{CIPM_AR_SHARE, CIPM_CO2_SHARE, CIPM_N2_SHARE, CIPM_O2_SHARE};
use crate::radiation::column::{ColumnCache, Profile, outgoing_longwave, skin_temperature};
use crate::radiation::gases::PartialPressures;
use crate::radiation::methane::stratospheric_share;
use crate::radiation::upper::UpperProfile;
use crate::surface::surface_vapour;
use crate::units::{
    Bar, DobsonUnit, Fraction, Kelvin, MetrePerSecondSquared, Pascal, WattPerSquareMetre,
};
use crate::water::{TRIPLE_POINT_PRESSURE, boiling_temperature};

/// The settings of a balance solve: the width under which a root's
/// bracket is narrow enough and the most steps of a root search.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solver {
    /// The width, K, under which a surface temperature is solved.
    pub tolerance: Kelvin,
    /// The most steps of one root search.
    pub iterations: usize,
}

/// Definition: the least outgoing radiation a bracket step divides by, a
/// share of the absorbed flux, 1e-3 (legacy `climate.rs` l.383 and 1170):
/// a guard against a step of `(absorbed / 0)^¼`; it does not change the
/// root bracketed.
pub const OLR_FLOOR: f64 = 1e-3;

/// Definition: how far past the `T⁴` estimate a bracket step goes, a
/// ratio, 1.0005 (legacy `climate.rs` l.384 and 1176), so that a column
/// radiating as `T⁴` is crossed in one step; it does not change the root.
pub const OVERSHOOT: f64 = 1.0005;

/// Definition: the least ratio of a bracket step, 1.001 (legacy
/// `climate.rs` l.384 and 1177), so that a search always moves up; it
/// does not change the root.
pub const LEAST_STEP: f64 = 1.001;

/// Definition: the hottest surface, K, [`bracket_up`] searches to, 1e6 K
/// (legacy `bracket`): a guard against a column that never radiates
/// enough, far above any surface the model makes. A body under a star
/// has a lower ceiling, its star's ([`second_law_ceiling`]).
pub const HOTTEST: Kelvin = Kelvin(1.0e6);

/// The hottest a surface lit by stars of effective temperatures `stars`
/// can settle at, K: the hottest of them, or [`HOTTEST`] without one.
///
/// Definition: the second law of thermodynamics. A body heated by a
/// star's light cannot grow hotter than the star's photosphere in a
/// steady state: an element hotter than every other would lose heat to
/// all of them (study 41, issue #775). A greenhouse raises the surface
/// over its equilibrium temperature, never over its source's.
///
/// The bound holds for the starlight alone: under a greenhouse the
/// body's internal heat is amplified as the starlight is, and a body
/// heated from inside can be hotter than its star. What makes the cap
/// hold in the model is the ratio of the internal heat, 0.2 to 4.3 W/m²
/// on the runaways of study 41, to the light they absorb, 10³ to
/// 10⁶ W/m². A strongly tidally heated body under a cool star would be
/// clipped by it. When the ceiling binds the balance is unmet, and no
/// node of the cause tree says so yet (#782).
pub fn second_law_ceiling(stars: impl IntoIterator<Item = Kelvin>) -> Kelvin {
    stars
        .into_iter()
        .map(|t| t.0)
        .filter(|t| *t > 0.0)
        .reduce(f64::max)
        .map_or(HOTTEST, Kelvin)
}

/// Definition: the least emissivity a surface radiates with, 0.01, a
/// guard against a division by zero; every surface the model makes
/// radiates with more (frost emissivity, `science::surface`).
pub const LEAST_EMISSIVITY: f64 = 0.01;

/// A point of a function solved for: its argument and its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// The argument.
    pub x: f64,
    /// The function's value there.
    pub f: f64,
}

/// A root found by [`regula_falsi`]: the upper end of the last bracket,
/// where the function is at least zero, and the steps it took.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Root {
    /// The root.
    pub x: f64,
    /// The function evaluations made; under the cap when the search
    /// stopped by its tolerance.
    pub iterations: usize,
}

/// The `x` in `[low.x, high.x]` at which `f` (rising with `x`) crosses
/// zero, given `low.f < 0 <= high.f`: regula falsi with the Illinois rule
/// (Dowell & Jarratt 1971, *BIT* 11, 168, doi:10.1007/BF01934364), until
/// the bracket is narrower than `tolerance` or after `iterations`
/// evaluations. Returns the upper end, where `f >= 0`. A step that falls
/// outside the bracket (a flat or NaN chord) bisects instead.
pub fn regula_falsi(
    f: impl FnMut(f64) -> f64,
    low: Point,
    high: Point,
    tolerance: f64,
    iterations: usize,
) -> Root {
    regula_falsi_over(f, low, high, tolerance, iterations, f64::NEG_INFINITY)
}

/// [`regula_falsi`] for a caller that reads only `max(ceiling, root)`:
/// it also stops, before its next evaluation, once the upper end of its
/// bracket is at or under `ceiling`, and returns that end. Each step only
/// lowers the upper end and the root returned is the last one, so the
/// full search's root would be at or under `ceiling` too: the maximum is
/// `ceiling` either way, in fewer evaluations. Under a `ceiling` of
/// `-∞` (or NaN) it never stops early and is [`regula_falsi`].
pub fn regula_falsi_over(
    mut f: impl FnMut(f64) -> f64,
    mut low: Point,
    mut high: Point,
    tolerance: f64,
    iterations: usize,
    ceiling: f64,
) -> Root {
    let mut side = 0;
    for step in 0..iterations {
        if high.x - low.x < tolerance || high.x <= ceiling {
            return Root {
                x: high.x,
                iterations: step,
            };
        }
        let mut x = (low.x * high.f - high.x * low.f) / (high.f - low.f);
        if !(x > low.x && x < high.x) {
            x = 0.5 * (low.x + high.x);
        }
        let value = f(x);
        if value < 0.0 {
            low = Point { x, f: value };
            if side == -1 {
                high.f *= 0.5;
            }
            side = -1;
        } else {
            high = Point { x, f: value };
            if side == 1 {
                low.f *= 0.5;
            }
            side = 1;
        }
    }
    Root {
        x: high.x,
        iterations,
    }
}

/// Below and above the temperature, K, at which `excess = OLR − absorbed`
/// crosses zero going up from `start` (where it is below zero): steps of
/// `T ← T (absorbed / OLR(T))^¼ ·` [`OVERSHOOT`] (exact for an outgoing
/// radiation that grows as `T⁴`), at least [`LEAST_STEP`] each, the
/// outgoing radiation floored at [`OLR_FLOOR`] of `absorbed`. A step
/// never goes past `top` (K): there it stops with the last point as the
/// upper end, its `excess` still under zero if the crossing lies higher.
pub fn bracket_up(
    mut excess: impl FnMut(f64) -> f64,
    absorbed: f64,
    start: Point,
    top: Kelvin,
) -> (Point, Point) {
    let mut low = start;
    loop {
        let olr = (low.f + absorbed).max(OLR_FLOOR * absorbed);
        let x = (low.x * (absorbed / olr).powf(0.25) * OVERSHOOT)
            .max(low.x * LEAST_STEP)
            .min(top.0);
        let f = excess(x);
        let point = Point { x, f };
        if f >= 0.0 || x >= top.0 {
            return (low, point);
        }
        low = point;
    }
}

/// The skin temperature of the column of a body that absorbs `starlight`
/// (W/m², after its albedo): [`skin_temperature`] of the effective
/// temperature `(starlight / σ)^¼` (legacy `plateau_skin_k`, and the
/// `tropopause_k(T_eq)` of `surface_temperature_k`). A negative starlight
/// reads as none.
pub fn skin(starlight: WattPerSquareMetre) -> Kelvin {
    skin_temperature(Kelvin((starlight.0.max(0.0) / STEFAN_BOLTZMANN).powf(0.25)))
}

/// What the column of a body under `gases` must send out, W/m², from
/// `starlight` (after its albedo) and `heat` of internal heat. Under the
/// skin (`upper` `None`), the light less the share the stratosphere's
/// methane and haze take and radiate to space ([`stratospheric_share`]
/// under the [`skin`] of the light, the anti-greenhouse of McKay, Pollack
/// & Courtin 1991, doi:10.1126/science.11538492), plus the heat: the
/// skin's stratosphere knows nothing of that light. Under an `upper`
/// profile, all the light plus the heat: the equilibrium that made the
/// profile took the light each layer absorbs, the stratosphere's methane
/// and haze included ([`crate::radiation::albedo::UpperLight`]), and
/// sends it out in the column's own outgoing radiation, so the share
/// taken off as well would count it twice (issue #1331, Wiki study 87).
/// A negative light or heat reads as none.
pub fn absorbed(
    starlight: WattPerSquareMetre,
    gases: &PartialPressures,
    heat: WattPerSquareMetre,
    upper: Option<&UpperProfile>,
) -> WattPerSquareMetre {
    let light = starlight.0.max(0.0);
    let share = match upper {
        Some(_) => 0.0,
        None => stratospheric_share(gases, skin(starlight)).get(),
    };
    WattPerSquareMetre(light * (1.0 - share) + heat.0.max(0.0))
}

/// Mean surface temperature of a body with `gases` and the ozone column
/// `ozone` (none in an air without O₂) under `starlight`
/// (W/m² absorbed, after its albedo), plus its internal `heat`, whose
/// surface radiates with `emissivity` (1 for a black body, held within
/// [`LEAST_EMISSIVITY`] to 1), on `gravity`.
///
/// The temperature at which the outgoing radiation of the climate's
/// column built as `profile` says ([`Profile::CLIMATE`], or
/// [`Profile::CO2_PLATEAU`] for a body whose CO₂ condenses in it),
/// times the emissivity, balances what the
/// surface [`absorbed`]; the column's stratosphere sits at the [`skin`]
/// of the light. Under the skin the column radiates no more than its
/// surface, so the grey body `(absorbed / ε σ)^¼` is a lower bound, and so is the
/// temperature at which the vapour of `gases` boils (a runaway's steam is
/// all in its air: its surface cannot be colder). Without air the surface
/// sits at that lower bound: the light and the heat alone. The root is
/// bracketed by [`bracket_up`] and found by [`regula_falsi`] within
/// `solver.tolerance`, at most `ceiling` ([`second_law_ceiling`] of the
/// body's stars): a column that still radiates less than the surface
/// absorbs there leaves the surface at the ceiling, the balance unmet
/// (study 41). A lower bound over the ceiling is kept. Under an `upper`
/// profile the column takes the upper atmosphere's temperatures instead
/// of the skin's ([`outgoing_longwave`], issue #852); with `None`, the
/// skin's.
///
/// # Errors
///
/// [`Unbalanced`] under an `upper` profile whose column, at the grey
/// body and one `solver.tolerance` under it, already sends out more than
/// the surface absorbs, when the vapour's boiling point is not above the
/// grey body: the column can radiate more than its surface, so the grey
/// body is no balance (issue #850).
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one balance, and the caller's cache"
)]
pub fn surface_temperature(
    starlight: WattPerSquareMetre,
    gases: &PartialPressures,
    ozone: DobsonUnit,
    heat: WattPerSquareMetre,
    emissivity: Fraction,
    gravity: MetrePerSecondSquared,
    solver: Solver,
    ceiling: Kelvin,
    profile: Profile,
    upper: Option<&UpperProfile>,
    cache: &mut ColumnCache,
) -> Result<Kelvin, Unbalanced> {
    surface_root(
        starlight, gases, ozone, heat, emissivity, gravity, solver, ceiling, profile, upper, cache,
    )
    .map(|root| Kelvin(root.x))
}

/// The balance that [`surface_temperature`] cannot find under an upper
/// profile: at the grey body, the lowest surface of the search, the
/// column already sends out more than the surface absorbs, and still
/// does one solver tolerance under it, so the grey body is no balance
/// and the search, which starts there, finds none (issue #850, Wiki
/// study 82). Under the skin the column sends out no more than its
/// surface, and the grey body is the balance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unbalanced {
    /// The grey body, K.
    pub lowest: Kelvin,
}

/// [`surface_temperature`] with the steps of its root search (none when
/// the lower bound is the answer).
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one balance, and the caller's cache"
)]
pub(crate) fn surface_root(
    starlight: WattPerSquareMetre,
    gases: &PartialPressures,
    ozone: DobsonUnit,
    heat: WattPerSquareMetre,
    emissivity: Fraction,
    gravity: MetrePerSecondSquared,
    solver: Solver,
    ceiling: Kelvin,
    profile: Profile,
    upper: Option<&UpperProfile>,
    cache: &mut ColumnCache,
) -> Result<Root, Unbalanced> {
    let absorbed = absorbed(starlight, gases, heat, upper).0;
    let e = emissivity.get().clamp(LEAST_EMISSIVITY, 1.0);
    let bare = (absorbed / (e * STEFAN_BOLTZMANN)).powf(0.25);
    if gases.total() <= 0.0 || bare <= 0.0 {
        return Ok(Root {
            x: bare,
            iterations: 0,
        });
    }
    let skin = skin(starlight);
    let mut excess = |t: f64| {
        e * outgoing_longwave(
            gases,
            ozone,
            Kelvin(t),
            skin,
            gravity,
            profile,
            upper,
            cache,
        )
        .0 - absorbed
    };
    let vapour = Pascal::from(Bar(gases.h2o));
    let condenses = if vapour.0 > TRIPLE_POINT_PRESSURE.0 {
        boiling_temperature(vapour).map_or(0.0, |t| t.0)
    } else {
        0.0
    };
    let lowest = bare.max(condenses);
    let start = Point {
        x: lowest,
        f: excess(lowest),
    };
    if start.f >= 0.0 {
        // Under an upper profile the column can send out more than its
        // surface: the grey body is a balance only when the excess falls
        // below zero within the tolerance under it (#850). The boiling
        // point is a floor of the vapour's phase, kept.
        if upper.is_some() && condenses <= bare && excess(bare - solver.tolerance.0) >= 0.0 {
            return Err(Unbalanced {
                lowest: Kelvin(bare),
            });
        }
        return Ok(Root {
            x: lowest,
            iterations: 0,
        });
    }
    let top = Kelvin(ceiling.0.max(lowest));
    let (low, high) = bracket_up(&mut excess, absorbed, start, top);
    if high.f < 0.0 {
        return Ok(Root {
            x: high.x,
            iterations: 0,
        });
    }
    Ok(regula_falsi(
        excess,
        low,
        high,
        solver.tolerance.0,
        solver.iterations,
    ))
}

/// Calibration: the surfaces, K, over which the moist plateau averages
/// the outgoing radiation of a saturated column: 500 to 640 K every 20 K,
/// past the curve's maximum near 360 K (legacy `PLATEAU_SURFACES_K`).
/// Study 25 ("Solver constants"): on surfaces every 10 K and up to
/// 700 K the plateau moves by under 0.5 W/m², a convergence test in
/// tier 3. Boukrouche et al. 2021 (*ApJ* 919, 130, §III.1) find the
/// radiation flat over these surfaces, without setting where to sample.
pub const PLATEAU_SURFACES: [Kelvin; 8] = [
    Kelvin(500.0),
    Kelvin(520.0),
    Kelvin(540.0),
    Kelvin(560.0),
    Kelvin(580.0),
    Kelvin(600.0),
    Kelvin(620.0),
    Kelvin(640.0),
];

/// Definition: the most steps of the plateau's fixed point with its skin,
/// 8 (legacy `plateau_w_m2`): the skin moves the plateau by under
/// 0.1 W/m², so a few steps settle it.
pub const PLATEAU_ITERATIONS: usize = 8;

/// Definition: the change of the plateau, W/m², under which its fixed
/// point has settled, 0.01 (legacy `plateau_w_m2`).
pub const PLATEAU_SETTLED: WattPerSquareMetre = WattPerSquareMetre(0.01);

/// Source: the Simpson–Nakajima limit, W/m², 282 line by line (Goldblatt,
/// Robinson, Zahnle & Crisp 2013, *Nature Geosci.* 6, 661,
/// doi:10.1038/ngeo1892, Fig. 2: "the Simpson-Nakajima radiation limit
/// emerges as 282 W m-2"); Boukrouche, Lichtenberg & Pierrehumbert 2021
/// (*ApJ* 919, 130, §III.1) find 283 and Hamano et al. 2015 (*ApJ* 806,
/// 216, §3) 280 (audit, Wiki study 19). The anchor of the moist plateau,
/// and the start of its fixed point.
pub const SIMPSON_NAKAJIMA_W_M2: WattPerSquareMetre = WattPerSquareMetre(282.0);

/// Definition: Earth's dry air, bar: the reference dry air of the
/// CIPM-2007 formula (Picard et al. 2008, Table 1: N₂, O₂, argon and CO₂,
/// its 27 ppm of minor gases left out) times the weight of Earth's dry
/// air ([`EARTH_DRY_AIR_WEIGHT`]), about 0.98728 bar in all: the dry air
/// the model's own Earth weighs (Wiki study 77). It replaces legacy's
/// 0.78 bar of N₂, 0.21 of O₂ and 400 ppm of CO₂ without argon (#1229).
/// The air of Earth's moist plateau ([`EARTH_MOIST_PLATEAU`]), the
/// reference of the diffusion
/// ([`crate::energy_balance::diffusion::EARTH_AIR`]) and of the radiation
/// tests.
pub const EARTH_DRY_AIR: PartialPressures = PartialPressures {
    n2: CIPM_N2_SHARE * EARTH_DRY_AIR_WEIGHT.0,
    co2: CIPM_CO2_SHARE * EARTH_DRY_AIR_WEIGHT.0,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: CIPM_O2_SHARE * EARTH_DRY_AIR_WEIGHT.0,
    ar: CIPM_AR_SHARE * EARTH_DRY_AIR_WEIGHT.0,
};

/// The moist plateau, W/m², of the `dry` air and the ozone column `ozone`
/// over a saturated surface,
/// its vapour ([`surface_vapour`]) capped by the `water` supply, on
/// `gravity` and the column of `profile`: the mean outgoing radiation over
/// `surfaces` (the [`PLATEAU_SURFACES`]) under the [`skin`] of a body
/// that absorbs it ([`plateau_step`]), the two solved together by a
/// fixed-point iteration from `start`, at most [`PLATEAU_ITERATIONS`]
/// steps, until a step moves it by under [`PLATEAU_SETTLED`].
///
/// The asymptote of a moist column, whose emission comes from levels
/// pinned to water's saturation curve: the Simpson–Nakajima limit
/// ([`SIMPSON_NAKAJIMA_W_M2`]). A body's own plateau starts from Earth's
/// at its ozone ([`earth_moist_plateau_under`]; legacy
/// `moist_plateau_of`), through [`moist_plateau_above`].
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one plateau, and the caller's cache"
)]
pub fn moist_plateau(
    dry: &PartialPressures,
    ozone: DobsonUnit,
    water: Bar,
    gravity: MetrePerSecondSquared,
    profile: Profile,
    surfaces: &[Kelvin],
    start: WattPerSquareMetre,
    cache: &mut ColumnCache,
) -> WattPerSquareMetre {
    let mut step = |p| plateau_step(dry, ozone, water, gravity, profile, surfaces, p, cache);
    let first = step(start);
    settle_plateau(start, first, step)
}

/// The larger of `floor` and the moist plateau [`moist_plateau`] solves
/// from `floor`, with the same inputs: a runaway's own plateau held up
/// by the floor of Earth's ([`earth_moist_plateau_under`]).
///
/// It takes one step from `floor` and stops there, returning `floor`,
/// when that step lands at or below it. The step [`plateau_step`] is the
/// mean outgoing radiation under the [`skin`] of the plateau: the skin
/// rises with the plateau, and the radiation does not fall as the skin
/// warms (tier 1, `the_plateau_step_rises_with_the_skin`), so the step
/// is a non-decreasing map and its iterates from `floor` move one way.
/// A first step at or below `floor` means every later one is too, and
/// the solved plateau ends at or below `floor`: the answer is `floor`,
/// with every later step of a full solve skipped (up to 7; a full solve
/// took 5.8 steps on average in #806). A first step
/// above `floor` goes on as [`moist_plateau`] does, the same steps, so
/// both ways the result equals `max(moist_plateau(.., floor, ..), floor)`
/// (#806: 37 of the 40 own plateaus of `system --seed 1..40`, the
/// tier-2 references and a Venus-like draw settle below the floor).
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one plateau, and the caller's cache"
)]
pub fn moist_plateau_above(
    dry: &PartialPressures,
    ozone: DobsonUnit,
    water: Bar,
    gravity: MetrePerSecondSquared,
    profile: Profile,
    surfaces: &[Kelvin],
    floor: WattPerSquareMetre,
    cache: &mut ColumnCache,
) -> WattPerSquareMetre {
    let mut step = |p| plateau_step(dry, ozone, water, gravity, profile, surfaces, p, cache);
    let first = step(floor);
    if first.0 <= floor.0 {
        return floor;
    }
    WattPerSquareMetre(settle_plateau(floor, first, step).0.max(floor.0))
}

/// One step of the moist plateau's fixed point ([`moist_plateau`]): the
/// mean outgoing radiation, W/m², over `surfaces` of a saturated column
/// whose vapour the `water` supply caps, under the [`skin`] of a body
/// that absorbs `plateau`.
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one plateau, and the caller's cache"
)]
pub(crate) fn plateau_step(
    dry: &PartialPressures,
    ozone: DobsonUnit,
    water: Bar,
    gravity: MetrePerSecondSquared,
    profile: Profile,
    surfaces: &[Kelvin],
    plateau: WattPerSquareMetre,
    cache: &mut ColumnCache,
) -> WattPerSquareMetre {
    let skin = skin(plateau);
    let sum: f64 = surfaces
        .iter()
        .map(|&t| {
            let gases = PartialPressures {
                h2o: surface_vapour(t, water).0,
                ..*dry
            };
            outgoing_longwave(&gases, ozone, t, skin, gravity, profile, None, cache).0
        })
        .sum();
    WattPerSquareMetre(sum / surfaces.len() as f64)
}

/// The moist plateau's fixed point from `start`, whose first step
/// `first` the caller took: at most [`PLATEAU_ITERATIONS`] steps in all,
/// until a step moves it by under [`PLATEAU_SETTLED`].
fn settle_plateau(
    start: WattPerSquareMetre,
    first: WattPerSquareMetre,
    mut step: impl FnMut(WattPerSquareMetre) -> WattPerSquareMetre,
) -> WattPerSquareMetre {
    let (mut plateau, mut next) = (start, first);
    for taken in 1..=PLATEAU_ITERATIONS {
        let settled = (next.0 - plateau.0).abs() < PLATEAU_SETTLED.0;
        plateau = next;
        if settled || taken == PLATEAU_ITERATIONS {
            break;
        }
        next = step(plateau);
    }
    plateau
}

/// Definition: the ozone column of the ozone-free reference plateau
/// ([`EARTH_MOIST_PLATEAU`]), none: the plateau checked against the
/// Simpson–Nakajima limit ([`SIMPSON_NAKAJIMA_W_M2`]), Goldblatt et al.
/// 2013's 282 W/m², that of "a pure water atmosphere: neither any
/// background gas nor any greenhouse gas other than water" (*Nature
/// Geosci.* 6, 661, accepted manuscript p. 4). The plateau also holds
/// Earth's N₂, O₂, argon and CO₂ ([`EARTH_DRY_AIR`]), which Goldblatt's does
/// not: the column's test holds that its CO₂ (400 ppm to 1 %) and N₂
/// (one to three Earth's) move its outgoing radiation by under 3 %
/// (`the_plateau_ignores_co2_and_nitrogen`; its O₂ is not varied). Earth holds 300 DU; a
/// runaway's floor takes the runaway's own ozone
/// ([`earth_moist_plateau_under`]; `docs/science/ozone.md`, "Ozone on
/// the moist plateau", #761).
pub const EARTH_PLATEAU_OZONE: DobsonUnit = DobsonUnit(0.0);

/// Calibration: the column's own moist plateau on Earth's dry air
/// ([`EARTH_DRY_AIR`]), W/m², with all the water it can hold, without
/// ozone ([`EARTH_PLATEAU_OZONE`]), on the standard gravity and the
/// plateau's clear, saturated, fine column ([`Profile::PLATEAU`]): the
/// plateau checked against the Simpson–Nakajima limit
/// ([`SIMPSON_NAKAJIMA_W_M2`]), which a runaway's albedo binds at its
/// star's limit ([`runaway_albedo`]) when its air holds no ozone.
/// Solved by [`moist_plateau`] from [`SIMPSON_NAKAJIMA_W_M2`] over the
/// [`PLATEAU_SURFACES`] (system engine 8, the gases' heat capacity read
/// at their temperature, #828; re-measured on system engine 65, the
/// CIPM air of #1229, 289.7107 before; re-measured on system engine 68,
/// the condensation onsets found exactly of #999, 289.7163 before) and
/// written down to the last bit: it
/// settles in one step (the second moves it by under 1e-13 W/m²), and
/// was solved once per process before (about 0.2 s, #806). A change of
/// the column, its gases or the plateau's inputs moves it: tier 1
/// (`the_earth_plateau_is_the_solved_plateau`) solves it again and
/// fails until this value is re-measured. Page:
/// `docs/science/radiative-transfer.md`, "Calibration of Earth's moist
/// plateau".
pub const EARTH_MOIST_PLATEAU: WattPerSquareMetre = WattPerSquareMetre(289.718_073_992_314_43);

/// The moist plateau of Earth's dry air ([`EARTH_DRY_AIR`]) holding
/// `ozone` in its infrared column, otherwise as [`EARTH_MOIST_PLATEAU`]
/// (all the water it can hold, the standard gravity,
/// [`Profile::PLATEAU`]), started from it, through `cache`: the floor
/// of a runaway's own plateau, taken at the runaway's own ozone. Ozone's
/// 9.6 µm band lies in water's 10 µm window, whose least opacity sets
/// the limit, so ozone lowers it (Goldblatt et al. 2013, p. 6: "any
/// additional opacity here would raise the τλ = 1 surface to a higher
/// altitude that radiates at a lower temperature"); a floor without it
/// would hand an ozone-bearing runaway a plateau its air cannot send
/// out (#761). No ozone (zero, or a negative or NaN column read as
/// none) returns [`EARTH_MOIST_PLATEAU`] itself, with no solve.
pub fn earth_moist_plateau_under(ozone: DobsonUnit, cache: &mut ColumnCache) -> WattPerSquareMetre {
    let Some(ozone) = floor_ozone(ozone) else {
        return EARTH_MOIST_PLATEAU;
    };
    moist_plateau(
        &EARTH_DRY_AIR,
        ozone,
        Bar(f64::INFINITY),
        STANDARD_GRAVITY,
        Profile::PLATEAU,
        &PLATEAU_SURFACES,
        EARTH_MOIST_PLATEAU,
        cache,
    )
}

/// The ozone column [`earth_moist_plateau_under`] solves a floor under:
/// `None` for no ozone, a column of zero, a negative or a NaN one, whose
/// floor is [`EARTH_MOIST_PLATEAU`] itself.
fn floor_ozone(ozone: DobsonUnit) -> Option<DobsonUnit> {
    (ozone.0 > 0.0).then_some(ozone)
}

/// Definition: the least and greatest Bond albedo of a body in a water
/// runaway, 0 and 0.9 (legacy `RUNAWAY_ALBEDO`): a guard; over the fit's
/// 2600 to 7200 K, [`runaway_albedo`] runs from about 0.07 to 0.34 on the
/// rewrite's 289.7 W/m² plateau (study 25, "The runaway branch", derived
/// 0.087 to 0.357 on legacy's 283.5 W/m²).
pub const RUNAWAY_ALBEDO: (f64, f64) = (0.0, 0.9);

/// The Bond albedo under which a body in a water runaway, round a star
/// of effective temperature `star`, absorbs its moist `plateau` exactly
/// at the star's runaway limit `S_rg` ([`runaway_flux`]):
/// `A_rg = 1 − 4 F / (S_rg S₀)`, `S₀` the [`SOLAR_IRRADIANCE`](crate::constants::SOLAR_IRRADIANCE)
/// (the unit of [`runaway_flux`]'s flux), held
/// within [`RUNAWAY_ALBEDO`] (a `Definition:` of study 25, "The runaway
/// branch"; legacy `moist_albedo`, whose `REFERENCE_ALBEDO` is not
/// ported). On the rewrite's Earth plateau ([`EARTH_MOIST_PLATEAU`],
/// about 289.7 W/m²) it is about 0.23 round the Sun: a consequence of the
/// plateau, not a target (study 25 derived 0.247 from legacy's
/// 283.5 W/m²).
///
/// # Panics
///
/// On a NaN `plateau` or `star`: the climate solver checks its plateau
/// before it reads this law (#1247).
pub fn runaway_albedo(star: Kelvin, plateau: WattPerSquareMetre) -> Fraction {
    let limit = WattPerSquareMetre::from(runaway_flux(star)).0;
    let albedo = 1.0 - 4.0 * plateau.0 / limit;
    let (least, greatest) = RUNAWAY_ALBEDO;
    Fraction::new(albedo.clamp(least, greatest)).expect("a held albedo of a finite plateau")
}

/// Calibration: the steam column, bar, over which a runaway's Bond albedo
/// moves from its derived one to the moist `A_rg` ([`runaway_albedo`]),
/// the e-folding of the blend [`steam_share`], 1 bar (legacy
/// `STEAM_ALBEDO_BAR`). Kopparapu et al. 2013 (*ApJ* 765, 131, §III.1)
/// reach the moist limit "at a surface temperature of 340 K" and the
/// albedo's minimum "at a surface temperature of 400 K"; water's
/// saturation there is 0.27188 and 2.4577 bar (NIST Chemistry WebBook):
/// the e-folding sits between. Searched and not found: the vapour column
/// at the runaway limit as a number, in Kopparapu et al. 2013 and 2014
/// and Goldblatt et al. 2013 (study 25, "The runaway branch").
pub const STEAM_ALBEDO_BAR: Bar = Bar(1.0);

/// The weight of the moist albedo in a runaway's Bond albedo for `steam`
/// in its air: `1 − exp(−steam / STEAM_ALBEDO_BAR)`
/// ([`STEAM_ALBEDO_BAR`]). The albedo is `A + (A_rg − A) · share`, so a
/// runaway losing the last of its steam goes back to its derived albedo
/// `A` with no jump. A negative or NaN steam reads as none.
pub fn steam_share(steam: Bar) -> Fraction {
    let share = 1.0 - (-steam.0.max(0.0) / STEAM_ALBEDO_BAR.0).exp();
    Fraction::new(share).expect("1 − exp(−x) of x ≥ 0 is a fraction")
}

#[cfg(test)]
#[path = "balance_tests.rs"]
mod tests;
