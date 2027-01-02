//! The draws of a planet's composition, each from its own sub-seed of the
//! seed the caller passes (`planet/cmf`, `planet/water`,
//! `planet/radiogenic`, `planet/envelope`, `planet/volatiles`,
//! `planet/snowball`, `planet/winds`, `planet/storms`), so that changing one
//! draw never moves another.
//! `Chain` and `model` both pass the trial seed.
//!
//! Why a planet is a water world is recorded beside its water: a flag
//! derived from the orbit and the ice line (formed beyond it) and, inside
//! the ice line only, a flag (migrated in from beyond it), drawn or set by
//! an asked archetype. The water fraction is a leaf of its own.
//!
//! Every draw is uniform between published bounds (log-uniform for the dry
//! water, which spans three decades): one uniform number in the open
//! interval (0, 1) per value, from a ChaCha8 stream. Same-platform results
//! are bit-identical.
//!
//! The draw parameters live here, not in `science`: they are properties of
//! how the engine draws a planet, not laws of physics.
//!
//! An asked archetype's composition (`archetype::composition`, the
//! trial's `archetype`) replaces the draws it sets: the core mass
//! fraction, the water fraction (with the migration flag an input inside
//! the ice line, `true` for a moon with ice, else `false`) and the
//! envelope fraction become `Provenance::Input` leaves. Their sub-seeds
//! are still derived and drawn, so the other draws do not move; `Chain`
//! and `model` read the same trial, so the same composition. An
//! archetype's envelope floor only raises the low end of the envelope
//! draw, which stays drawn. A giant's moon draws no iron: its core mass
//! fraction is imposed (#1657), 0 under a hydrated core (#1407).

use super::codes;
use super::envelope::envelope_fraction;
use super::ice_shell::UNCONSOLIDATED_CORE_PA;
use super::interior::{InteriorError, hydrated_central_pressure};
use crate::Trial;
use crate::archetype::{self, ArchetypeComposition};
use crate::random::{normal, uniform};
use rand_chacha::ChaCha8Rng;
use rand_core::SeedableRng;
use science::constants::{GANYMEDE_CORE_MASS_FRACTION, TITAN_CORE_DENSITY};
use science::giant_storms::{
    GREAT_SPOT_CYCLE, JUPITER_SPOT_AGE, SATURN_SPOT_AGE, WHITE_SPOT_CYCLE,
};
use science::units::{Dex, EarthMass, Fraction, Gyr, KilogramPerCubicMetre};
use science::volatiles::VOLATILE_SPREAD;
use timeline::{
    Code, Hemisphere, NodeId, Provenance, Seed, StormProfile, Storms, Trace, Traced, WindProfile,
};

/// Source: Elkins-Tanton & Seager 2008, "Coreless Terrestrial Exoplanets"
/// (arXiv:0808.1908), section 2, p. 2-3: a planet may form with no
/// metallic core, so a core mass fraction of 0 is the physical floor
/// (`draw-bounds.md` section 1; a measured planet's fit reaches it, Brinkman
/// et al. 2024, arXiv:2409.08361, Table 2, p. 6). The lower bound of the
/// uniform draw.
const CMF_MIN: f64 = 0.0;

/// Source: Plotnykov & Valencia 2020, MNRAS 499, 932 (arXiv:2010.06480),
/// abstract and Fig. 8 caption p. 10: "what seems to be the maximum iron
/// enrichment that rocky planets attain during formation (rho0 ~ 6 and cmf
/// ~ 0.8)". The upper bound of the uniform draw.
const CMF_MAX: f64 = 0.8;

/// Source: Raymond, Quinn & Lunine 2007, Astrobiology 7
/// (arXiv:astro-ph/0510285), Table 1 p. 20, solar system rows (water
/// contents of Morbidelli et al. 2000): Mercury, the driest planet, 1e-5 of
/// its mass. The lower bound of the log-uniform dry draw
/// (`draw-bounds.md` section 2a; Izidoro & Piani 2022, arXiv:2302.02674
/// p. 9, give <= 7e-5 for the Vestan mantle).
const DRY_WATER_MIN: f64 = 1.0e-5;

/// Source: Izidoro & Piani 2022, "Origin of Water in the Terrestrial
/// Planets" (arXiv:2302.02674), p. 7: planets formed inside the snowline
/// are expected to hold "potentially lower than 1 wt.%" of water, 1e-2 of
/// their mass. The upper bound of the log-uniform dry draw.
const DRY_WATER_MAX: f64 = 1.0e-2;

/// Source: Marboeuf et al. 2014, A&A 570, A35 (arXiv:1407.7271), p. 11-12:
/// the ices of planetesimals beyond the snow line are 10 % to 60 % of
/// their total mass, so 0.1 (all ices, an upper estimate of the least
/// water share; `draw-bounds.md` section 2b). The lower bound of the
/// uniform icy draw.
const ICY_WATER_MIN: f64 = 0.1;

/// Source: Zeng et al. 2019, PNAS 116, 9723, p. 7 and p. 20: the ice
/// fraction of icy planets is at most 2/3 (solar rock to water ratio),
/// rounded to 0.67. The upper bound of the uniform icy draw.
const ICY_WATER_MAX: f64 = 0.67;

/// Calibration: chance that a planet inside the ice line formed beyond it
/// and migrated in with its ices, 0.1, as in legacy. Searched: a
/// published fraction of migrated water-rich planets; none found (Luque &
/// Palle 2022 say they exist, with no fraction in the main text; study
/// `heat-and-composition.md` section B7).
const MIGRATION_CHANCE: f64 = 0.1;

/// Source: Nimmo et al. 2020, arXiv:2011.04791, p. 5: the 1-99 % range of
/// [Eu/Mg] in the Hypatia catalogue is about -0.5 to +0.5 dex (30 % to
/// 300 %), "conservative" (appendix p. 13). The half-width of the uniform
/// radiogenic draw, dex of the rock's own (`draw-bounds.md` section 3),
/// on uranium and thorium: potassium stays at the rock's (study 76).
const RADIOGENIC_HALF_RANGE_DEX: f64 = 0.5;

/// The composition a trial draws. The core mass fraction, the water
/// fraction, the migration flag, the radiogenic abundance and, below
/// 30 M_E, the envelope fraction are drawn leaves of the trace, or input
/// leaves when the trial's archetype imposes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Drawn {
    /// Core mass fraction of the planet without its water, imposed on a
    /// giant's moon (#1657): the core is
    /// `cmf (1 - w) M`, the share of the refractory mass.
    pub core_mass_fraction: Traced<Fraction>,
    /// Whether the planet formed at or beyond the ice line, derived from
    /// the semi-major axis and the ice line.
    pub formed_beyond_ice_line: Traced<bool>,
    /// Whether the planet migrated in from beyond the ice line, drawn with
    /// [`MIGRATION_CHANCE`] or set by an asked archetype; for a moon,
    /// whether its ice comes from beyond its host's ice line. `None` beyond
    /// the ice line, where there is nothing to migrate from (its uniform is
    /// still consumed).
    pub migrated: Option<Traced<bool>>,
    /// Water mass fraction of the planet without its envelope (bulk
    /// water): icy for a water world, dry otherwise. A planet with an
    /// envelope fraction `f` holds `w (1 - f) M` of water; without an
    /// envelope, `w M`.
    pub water_fraction: Traced<Fraction>,
    /// Density of the iron-free hydrated rock that takes the mantle's
    /// place, an input leaf when the asked archetype sets it, imposed on a
    /// drawn icy moon by [`keeps_hydrated_core`]; `None` keeps the drawn
    /// mantle.
    pub rock_density: Option<Traced<KilogramPerCubicMetre>>,
    /// Radiogenic abundance, dex of Earth's.
    pub radiogenic_abundance: Traced<Dex>,
    /// Primordial hydrogen-helium envelope mass fraction of the whole
    /// planet, drawn by mass regime (`planet/envelope`) below 30 M_E; a
    /// gas giant's is derived, `1 - Mz / M`, from its mass and
    /// [`Self::heavy_mass`].
    pub envelope_fraction: Traced<Fraction>,
    /// A gas giant's total heavy-element mass, drawn; `None` below
    /// 30 M_E.
    pub heavy_mass: Option<Traced<EarthMass>>,
    /// The scatter of each volatile budget around its rule.
    pub volatiles: VolatileScatter,
}

/// The scatter of each volatile budget around its rule, dex: log-normal,
/// `N(0, VOLATILE_SPREAD)` in dex, drawn in the order CO2, N2, S, CH4,
/// NH3 from one sub-seed (`planet/volatiles`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct VolatileScatter {
    /// CO2.
    pub co2: Traced<Dex>,
    /// N2.
    pub n2: Traced<Dex>,
    /// Sulfur.
    pub s: Traced<Dex>,
    /// CH4.
    pub ch4: Traced<Dex>,
    /// NH3.
    pub nh3: Traced<Dex>,
}

impl Drawn {
    /// A water world: formed beyond the ice line or migrated from there,
    /// or an asked moon whose ice comes from there. Its water is a layer
    /// of its own; a dry planet's stays bound in the mantle.
    pub(crate) fn is_water_world(&self) -> bool {
        *self.formed_beyond_ice_line.value() || self.migrated.is_some_and(|m| *m.value())
    }
}

/// The three values of the water sub-seed, drawn in this fixed order
/// whatever the branch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WaterDraws {
    /// The dry water fraction, log-uniform from [`DRY_WATER_MIN`] to
    /// [`DRY_WATER_MAX`].
    pub dry: f64,
    /// The icy water fraction, uniform from [`ICY_WATER_MIN`] to
    /// [`ICY_WATER_MAX`].
    pub icy: f64,
    /// Whether the planet migrated in (it matters only inside the ice line).
    pub migrated: bool,
}

/// The labels the sub-seeds are derived with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Labels {
    pub core: &'static str,
    pub water: &'static str,
    pub radiogenic: &'static str,
    pub envelope: &'static str,
    pub volatiles: &'static str,
    pub snowball: &'static str,
    pub life: &'static str,
    pub terrain: &'static str,
    pub winds: &'static str,
    pub storms: &'static str,
}

/// The labels of the engine.
pub(crate) const LABELS: Labels = Labels {
    core: "planet/cmf",
    water: "planet/water",
    radiogenic: "planet/radiogenic",
    envelope: "planet/envelope",
    volatiles: "planet/volatiles",
    snowball: "planet/snowball",
    life: "planet/life",
    terrain: "planet/terrain",
    winds: "planet/winds",
    storms: "planet/storms",
};

/// What an archetype's backward search changes in a draw (#1079): `dex`
/// added to the `log10` of each asked volatile factor (CO2, N2, S, CH4,
/// NH3), and the target whose miss set it, recorded as the cause of the
/// shifted scatter in place of its input leaf.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Shift {
    pub dex: [f64; 5],
    pub cause: [Option<NodeId>; 5],
}

/// Draws the composition of `trial` from `seed` and records it. The
/// caller chooses the seed: the trial's, for `Chain` and `model` alike.
pub(crate) fn draw(seed: Seed, trial: &Trial, trace: &mut Trace) -> Result<Drawn, InteriorError> {
    draw_shifted(seed, trial, trace, &Shift::default())
}

/// [`draw`] with the search's `shift` on the asked volatile factors.
pub(crate) fn draw_shifted(
    seed: Seed,
    trial: &Trial,
    trace: &mut Trace,
    shift: &Shift,
) -> Result<Drawn, InteriorError> {
    draw_labelled(seed, trial, trace, &LABELS, shift)
}

/// [`draw_shifted`] with other labels: the tests use it to show the draws
/// are independent.
pub(crate) fn draw_labelled(
    seed: Seed,
    trial: &Trial,
    trace: &mut Trace,
    labels: &Labels,
    shift: &Shift,
) -> Result<Drawn, InteriorError> {
    let beyond = formed_beyond_ice_line(trial);
    let moon = trial.heliocentric.is_some();
    let cmf = core_mass_fraction(seed.derive(labels.core));
    let water = water_draws(seed.derive(labels.water));
    let radiogenic = radiogenic_abundance(seed.derive(labels.radiogenic));
    let asked = trial.archetype.as_ref().and_then(archetype::composition);
    let envelope = envelope_fraction(
        seed.derive(labels.envelope),
        *trial.mass.value(),
        asked.and_then(|a| a.envelope_floor),
    )?;
    let scatter = volatile_scatter(seed.derive(labels.volatiles));
    let pick = |asked: Option<f64>, drawn: f64| {
        asked.map_or((drawn, Provenance::Drawn), |v| (v, Provenance::Input))
    };
    let cmf = match asked.and_then(|a| a.core_mass_fraction) {
        // Every giant's moon, and no other body, is chondritic: one that
        // keeps an iron core has Ganymede's (#1657).
        None if trial.chondritic.is_some() => (GANYMEDE_CORE_MASS_FRACTION, Provenance::Imposed),
        asked => pick(asked, cmf),
    };
    let radiogenic = pick(asked.and_then(|a| a.radiogenic_abundance), radiogenic);
    let (fraction, migrated) = match asked.and_then(|a: &ArchetypeComposition| a.water_fraction) {
        // An asked planet's water is held in the mantle: it did not
        // migrate. An asked moon's is ice from beyond the line, so a layer,
        // unless it has none (#1462).
        Some((lo, hi)) => {
            let water = if lo == hi {
                (lo, Provenance::Input)
            } else {
                let u = uniform_draw(seed.derive(labels.water).derive("asked"));
                (lo + (hi - lo) * u, Provenance::Drawn)
            };
            let icy_moon = moon && water.0 > 0.0;
            (water, (!beyond).then_some((icy_moon, Provenance::Input)))
        }
        None => {
            // An archetype may set the migration flag alone (`migrated`).
            // A drawn moon never migrated: its ice comes from its disc's
            // ice line alone (#1296).
            let (migration, provenance) = if moon {
                (false, Provenance::Imposed)
            } else {
                asked
                    .and_then(|a| a.migrated)
                    .map_or((water.migrated, Provenance::Drawn), |m| {
                        (m, Provenance::Input)
                    })
            };
            let fraction = if beyond || migration {
                water.icy
            } else {
                water.dry
            };
            (
                (fraction, Provenance::Drawn),
                (!beyond).then_some((migration, provenance)),
            )
        }
    };
    let envelope = match asked.and_then(|a| a.envelope_fraction) {
        Some(f) => ((f, Provenance::Input), None),
        // A moon grows in its giant's disc and captures no nebular gas: a
        // declared rule (#1296, `docs/science/how-many-moons.md`).
        None if moon => ((0.0, Provenance::Imposed), None),
        None => ((envelope.fraction, Provenance::Drawn), envelope.heavy_mass),
    };
    let rock_density = asked.and_then(|a| a.rock_density);
    let (cmf, rock_density) = if asked.is_none() && keeps_hydrated_core(trial, beyond, fraction.0)?
    {
        (
            (0.0, Provenance::Imposed),
            Some((TITAN_CORE_DENSITY.0, Provenance::Imposed)),
        )
    } else {
        (cmf, rock_density.map(|d| (d, Provenance::Input)))
    };
    record(
        trial,
        trace,
        beyond,
        cmf,
        fraction,
        rock_density,
        migrated,
        radiogenic,
        envelope,
        asked_scatter(asked, scatter, &shift.dex),
        shift.cause,
    )
}

/// The scatter of each volatile, dex, with its provenance: drawn, or
/// `log10` of the factor an asked archetype sets on that gas's rule (an
/// input), as legacy's overrides replaced the factor `10^scatter`, plus
/// the search's `shift`.
fn asked_scatter(
    asked: Option<&ArchetypeComposition>,
    scatter: [f64; 5],
    shift: &[f64; 5],
) -> [Leaf<f64>; 5] {
    let factors = asked.map_or([None; 5], |a| [a.co2, a.n2, None, a.ch4, a.nh3]);
    std::array::from_fn(|i| {
        factors[i].map_or((scatter[i], Provenance::Drawn), |f| {
            (f.log10() + shift[i], Provenance::Input)
        })
    })
}

/// Whether a drawn moon of `trial`, `water` of its mass in ice, keeps an
/// iron-free hydrated core, of Titan's density (Wiki study 126, #1407): an
/// icy moon of a giant (`beyond` its ice line) in no mean-motion resonance,
/// whose tides would dry its rock and part its iron; a moon
/// whose centre stays under [`UNCONSOLIDATED_CORE_PA`] keeps one even
/// there, as Enceladus does.
fn keeps_hydrated_core(trial: &Trial, beyond: bool, water: f64) -> Result<bool, InteriorError> {
    if trial.chondritic.is_none() || !beyond {
        return Ok(false);
    }
    if !trial.locked {
        return Ok(true);
    }
    let centre = hydrated_central_pressure(*trial.mass.value(), water, TITAN_CORE_DENSITY)?;
    Ok(centre < UNCONSOLIDATED_CORE_PA)
}

/// Whether `trial` sits at or beyond its ice line.
fn formed_beyond_ice_line(trial: &Trial) -> bool {
    trial.orbit.semi_major_axis.value().0 >= trial.ice_line.value().0
}

/// A value and the provenance of its leaf: drawn, or asked by the
/// archetype (an input).
pub(crate) type Leaf<T> = (T, Provenance);

#[expect(clippy::too_many_arguments, reason = "one argument per drawn leaf")]
fn record(
    trial: &Trial,
    trace: &mut Trace,
    beyond: bool,
    (cmf, cmf_provenance): Leaf<f64>,
    (water_fraction, water_provenance): Leaf<f64>,
    rock_density: Option<Leaf<f64>>,
    migrated: Option<Leaf<bool>>,
    (radiogenic, radiogenic_provenance): Leaf<f64>,
    ((envelope, envelope_provenance), heavy_mass): (Leaf<f64>, Option<EarthMass>),
    scatter: [Leaf<f64>; 5],
    causes: [Option<NodeId>; 5],
) -> Result<Drawn, InteriorError> {
    let cmf = Fraction::try_from(cmf).map_err(InteriorError::NotAFraction)?;
    let fraction = Fraction::try_from(water_fraction).map_err(InteriorError::NotAFraction)?;
    let core_mass_fraction =
        trace.leaf(Code::of(codes::CORE_MASS_FRACTION), cmf, cmf_provenance)?;
    let formed_beyond_ice_line = trace.record(
        Code::of(codes::FORMED_BEYOND_ICE_LINE),
        beyond,
        &[trial.orbit.semi_major_axis.node(), trial.ice_line.node()],
    )?;
    let migrated = migrated
        .map(|(m, provenance)| trace.leaf(Code::of(codes::MIGRATED), m, provenance))
        .transpose()?;
    let water_fraction = trace.leaf(Code::of(codes::WATER_FRACTION), fraction, water_provenance)?;
    let rock_density = rock_density
        .map(|(d, provenance)| {
            trace.leaf(
                Code::of(codes::ROCK_DENSITY),
                KilogramPerCubicMetre(d),
                provenance,
            )
        })
        .transpose()?;
    let heavy_mass = heavy_mass
        .map(|m| trace.leaf(Code::of(codes::HEAVY_MASS), m, Provenance::Drawn))
        .transpose()?;
    let envelope = Fraction::try_from(envelope).map_err(InteriorError::NotAFraction)?;
    // A gas giant's envelope is computed, `1 - Mz / M`, from its mass and
    // its drawn heavy-element mass; below 30 M_E it is drawn.
    let envelope_fraction = match heavy_mass {
        Some(heavy) => trace.record(
            Code::of(codes::ENVELOPE_FRACTION),
            envelope,
            &[trial.mass.node(), heavy.node()],
        )?,
        None => trace.leaf(
            Code::of(codes::ENVELOPE_FRACTION),
            envelope,
            envelope_provenance,
        )?,
    };
    // A shifted factor is the search's: its cause is the target it aims at.
    let mut scatter_leaf = |i: usize, code: &'static str| {
        let (dex, provenance) = scatter[i];
        match causes[i] {
            Some(target) => trace.record(Code::of(code), Dex(dex), &[target]),
            None => trace.leaf(Code::of(code), Dex(dex), provenance),
        }
    };
    let volatiles = VolatileScatter {
        co2: scatter_leaf(0, codes::VOLATILE_SCATTER_CO2)?,
        n2: scatter_leaf(1, codes::VOLATILE_SCATTER_N2)?,
        s: scatter_leaf(2, codes::VOLATILE_SCATTER_S)?,
        ch4: scatter_leaf(3, codes::VOLATILE_SCATTER_CH4)?,
        nh3: scatter_leaf(4, codes::VOLATILE_SCATTER_NH3)?,
    };
    Ok(Drawn {
        core_mass_fraction,
        formed_beyond_ice_line,
        migrated,
        water_fraction,
        rock_density,
        radiogenic_abundance: trace.leaf(
            Code::of(codes::RADIOGENIC_ABUNDANCE),
            Dex(radiogenic),
            radiogenic_provenance,
        )?,
        envelope_fraction,
        heavy_mass,
        volatiles,
    })
}

/// A uniform number from `low` to `high`.
fn uniform_between(rng: &mut ChaCha8Rng, low: f64, high: f64) -> f64 {
    low + (high - low) * uniform(rng)
}

/// The core mass fraction: uniform from [`CMF_MIN`] to [`CMF_MAX`], a share
/// of the refractory mass (the planet without its water).
pub(crate) fn core_mass_fraction(seed: Seed) -> f64 {
    let mut rng = ChaCha8Rng::seed_from_u64(seed.get());
    uniform_between(&mut rng, CMF_MIN, CMF_MAX)
}

/// The water values: the dry fraction (log-uniform), the icy fraction
/// (uniform) and the migration flag, drawn in this order whatever the
/// branch, so the stream does not depend on it.
pub(crate) fn water_draws(seed: Seed) -> WaterDraws {
    let mut rng = ChaCha8Rng::seed_from_u64(seed.get());
    let dry = uniform_between(&mut rng, DRY_WATER_MIN.ln(), DRY_WATER_MAX.ln()).exp();
    let icy = uniform_between(&mut rng, ICY_WATER_MIN, ICY_WATER_MAX);
    let migrated = uniform(&mut rng) < MIGRATION_CHANCE;
    WaterDraws { dry, icy, migrated }
}

/// The radiogenic abundance, dex of Earth's: uniform from -0.5 to +0.5.
pub(crate) fn radiogenic_abundance(seed: Seed) -> f64 {
    let mut rng = ChaCha8Rng::seed_from_u64(seed.get());
    uniform_between(
        &mut rng,
        -RADIOGENIC_HALF_RANGE_DEX,
        RADIOGENIC_HALF_RANGE_DEX,
    )
}

/// One uniform number in the open interval (0, 1) from `seed`: the
/// snowball draw (`seed.derive(LABELS.snowball)`), which a bistable
/// planet's climate compares with its snowball chance
/// (`climate::snowball::snowball_chance`), frozen under it; the life draw
/// (`LABELS.life`), which the life stage compares with
/// `planet::life::LIFE_CHANCE`; the terrain draw (`LABELS.terrain`),
/// which places a terrain unit's age within its renewal's range
/// (`crate::terrain`). It reads nothing of the trace, so the same planet
/// gets the same answer.
pub(crate) fn uniform_draw(seed: Seed) -> f64 {
    let mut rng = ChaCha8Rng::seed_from_u64(seed.get());
    uniform(&mut rng)
}

/// Calibration: the odds of Uranus's winds against Neptune's, even: the
/// Solar System has one of each, and no law says which an ice giant blows
/// (Wiki study 117 § 4 and choice 3, and choice 5 for a mini-Neptune, taken
/// as an ice giant by a guess; the user's of 2026-12-30;
/// `docs/science/gas-giant-bands.md`).
const URANUS_WINDS_CHANCE: f64 = 0.5;

/// The winds of `trial` without its star, if it is an enveloped planet and
/// no gas giant: its archetype's, or drawn on its `planet/winds` sub-seed,
/// the same at every date. Its colours and its heat go with them.
pub(crate) fn wind_profile(trial: &Trial) -> Leaf<WindProfile> {
    let asked = trial.archetype.as_ref().and_then(archetype::composition);
    if let Some(profile) = asked.and_then(|a| a.wind_profile) {
        return (profile, Provenance::Input);
    }
    let profile = if uniform_draw(trial.seed.derive(LABELS.winds)) < URANUS_WINDS_CHANCE {
        WindProfile::Uranus
    } else {
        WindProfile::Neptune
    };
    (profile, Provenance::Drawn)
}

/// Calibration: the odds of Jupiter's storms against Saturn's, even: the
/// Solar System has one of each, and no law says which giant has a great
/// spot (Wiki study 121, choice 1; the user's of 2026-12-31;
/// `docs/science/gas-giant-bands.md`).
const JUPITER_STORMS_CHANCE: f64 = 0.5;

/// Calibration: the odds of the north against the south for the storms of a
/// drawn giant, even: Jupiter's great spot is in the south, Saturn's hexagon
/// and White Spots in the north, and no law says why (study 121 § 4).
const NORTH_CHANCE: f64 = 0.5;

/// The storms of the gas giant `trial`, at the system's present: Jupiter's
/// or Saturn's own of 2026 for an asked one, else drawn on its
/// `planet/storms` sub-seed. `trial` is the draw's, at every date.
///
/// # Errors
///
/// Those of the trace.
pub(crate) fn storms(trial: &Trial, trace: &mut Trace) -> Result<Storms, InteriorError> {
    let asked = trial.archetype.as_ref().and_then(archetype::composition);
    let (profile, hemisphere, phase, provenance) = match asked.and_then(|a| a.storm_profile) {
        Some(StormProfile::Jupiter) => (
            StormProfile::Jupiter,
            Hemisphere::South,
            JUPITER_SPOT_AGE,
            Provenance::Input,
        ),
        Some(profile) => (
            profile,
            Hemisphere::North,
            SATURN_SPOT_AGE,
            Provenance::Input,
        ),
        None => {
            let mut rng = ChaCha8Rng::seed_from_u64(trial.seed.derive(LABELS.storms).get());
            let (profile, cycle) = if uniform(&mut rng) < JUPITER_STORMS_CHANCE {
                (StormProfile::Jupiter, GREAT_SPOT_CYCLE)
            } else {
                (StormProfile::Saturn, WHITE_SPOT_CYCLE)
            };
            let side = if uniform(&mut rng) < NORTH_CHANCE {
                Hemisphere::North
            } else {
                Hemisphere::South
            };
            (profile, side, cycle * uniform(&mut rng), Provenance::Drawn)
        }
    };
    let phase = trace.leaf(Code::of(codes::STORM_PHASE), phase, provenance)?;
    Ok(Storms {
        profile: trace.leaf(Code::of(codes::STORM_PROFILE), profile, provenance)?,
        hemisphere: trace.leaf(Code::of(codes::STORM_HEMISPHERE), hemisphere, provenance)?,
        epoch: trace.record(
            Code::of(codes::STORM_EPOCH),
            *trial.age.value() - Gyr::from(*phase.value()),
            &[trial.age.node(), phase.node()],
        )?,
    })
}

/// The snowball draw of `trial` with its provenance: [`uniform_draw`] of
/// its `planet/snowball` sub-seed, or, when the asked archetype sets
/// `snowball`, 0 (frozen wherever the climate has a frozen state, its
/// chance being above 0) or 1 (never, the chance being at most 1), as
/// legacy's `draw_inputs_with` set it: an outcome the archetype forces,
/// imposed (the design's "Requests and archetypes").
pub(crate) fn snowball_draw(trial: &Trial) -> Leaf<f64> {
    let asked = trial.archetype.as_ref().and_then(archetype::composition);
    asked.and_then(|a| a.snowball).map_or_else(
        || {
            (
                uniform_draw(trial.seed.derive(LABELS.snowball)),
                Provenance::Drawn,
            )
        },
        |frozen| (if frozen { 0.0 } else { 1.0 }, Provenance::Imposed),
    )
}

/// The volatile scatter, dex, in the order CO2, N2, S, CH4, NH3: each
/// `N(0, VOLATILE_SPREAD)`, two uniforms per number from one stream.
pub(crate) fn volatile_scatter(seed: Seed) -> [f64; 5] {
    let mut rng = ChaCha8Rng::seed_from_u64(seed.get());
    std::array::from_fn(|_| VOLATILE_SPREAD.0 * normal(&mut rng))
}

#[cfg(test)]
impl Drawn {
    /// A composition set by hand for `trial`, for a test that needs Earth's
    /// or a given kind of planet; whether it formed beyond the ice line
    /// still comes from the trial. `migrated` is `None` beyond the ice line;
    /// a `None` scatter gives 0 dex, imposed.
    #[expect(clippy::too_many_arguments, reason = "one argument per drawn leaf")]
    pub(crate) fn fixed(
        trial: &Trial,
        trace: &mut Trace,
        core_mass_fraction: f64,
        water_fraction: f64,
        radiogenic_abundance: f64,
        migrated: Option<bool>,
        envelope_fraction: f64,
        heavy_mass: Option<EarthMass>,
        scatter: Option<[f64; 5]>,
    ) -> Drawn {
        record(
            trial,
            trace,
            formed_beyond_ice_line(trial),
            (core_mass_fraction, Provenance::Drawn),
            (water_fraction, Provenance::Drawn),
            None,
            migrated.map(|m| (m, Provenance::Drawn)),
            (radiogenic_abundance, Provenance::Drawn),
            ((envelope_fraction, Provenance::Drawn), heavy_mass),
            scatter.map_or([(0.0, Provenance::Imposed); 5], |s| {
                s.map(|dex| (dex, Provenance::Drawn))
            }),
            [None; 5],
        )
        .unwrap()
    }
}
