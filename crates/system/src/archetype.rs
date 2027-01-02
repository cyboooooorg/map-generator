//! Archetypes: the named kinds of body a request can ask for.
//!
//! An archetype is split in two halves so that two sessions can work
//! at once:
//!
//! ```text
//! Archetype { id: ArchetypeId, placement: ArchetypePlacement, targets: ArchetypeTargets }
//! ```
//!
//! - `placement` is read by the system draw and filled by mapgen3: the
//!   host, the insolation or period band, the mass draw, the
//!   eccentricity, the tilt, the rotation and the age. `ocean-world` and `super-earth`
//!   cut their insolation band at the drawn host's runaway limit
//!   ([`Band::BelowRunaway`], #1066): legacy chose the ocean world's band
//!   inside the Sun's limit, 1.107 F⊕, but the rewrite draws the host's
//!   metallicity and age, and a cooler host's limit falls inside it.
//!   `super-earth` also raises its band's low end to the host's ice line
//!   ([`Band::Dry`], #1065), so that it forms dry around a bright host.
//! - `targets` is filled by mapgen1: the planet's inputs, the
//!   present-day targets and their tolerances.
//!
//! Beside the placement, [`composition`] gives what an archetype imposes
//! on its planet's composition ([`ArchetypeComposition`]), read only by
//! the planet chain (`planet::draws`): each value it sets replaces the
//! draw as an input leaf, on `Chain`'s path and `model`'s alike, but
//! the snowball state, an outcome it forces, is an imposed leaf.
//! `earth-like` sets Earth's core, its bulk water and no envelope (#695);
//! `mars-like` sets Mars's (#985), so that it never draws an icy bulk.
//! `mercury-like` and `venus-like` set their core and stay dry;
//! `ocean-world` and `super-earth`
//! set no envelope and their migration
//! flag (#695): the first is a water world, the second stays dry.
//! `earth-like`, `mars-like`, `venus-like` and `titan-like` set the factors
//! their volatile rules start from and the present air they aim at (#1079,
//! Wiki study 74); `earth-like` and `ocean-world` keep their temperate
//! state, as legacy's archetypes did (#695). Legacy's `life` pin of
//! `earth-like.toml` is not ported (the user's choice: forcing life
//! belongs to the request, #527). `earth-like` also sets Earth's
//! radiogenic abundance, as legacy's `radiogenic = 1.0` did.
//!
//! The seven moon archetypes (#1095) are ported from `legacy-final`:
//! [`moon`] gives the giant they orbit, how they formed, and their mass,
//! axis (in host radii) and eccentricity ranges, and [`composition`]
//! their ice share and Earth's U and Th. Asking one asks its host
//! ([`with_moon_hosts`]), and [`moons_for`] lists the moons of a copy of
//! a host. Not ported: `age_gyr` (the host carries the age), Titan's
//! legacy `ch4` and `n2` values (the rewrite pins its factors at the rule
//! itself, #534) and the partners of `[moon.resonance]` beyond their mass
//! ratio: the `laplace` flag and the outer 2:1 partner's mass (#1371) are
//! ported, the partner itself is not placed (the drawn chain's resonances, D2).
//!
//! The backward search (`planet::chain`) moves only the planet's own
//! volatile factors and records each target's outcome, reached or not,
//! with its cause, never as a silent miss.

use std::collections::BTreeMap;

use science::constants::{
    CALLISTO_CORE_DENSITY, CALLISTO_WATER_FRACTION, DAY, EARTH_CO2_WEIGHT,
    EARTH_CORE_MASS_FRACTION, EARTH_N2_WEIGHT, ENCELADUS_CORE_DENSITY, ENCELADUS_WATER_FRACTION,
    G2V_MASS, JUPITER_SIDEREAL_DAY, K0V_MASS, K2V_MASS, MARS_CORE_MASS_FRACTION, MARS_SIDEREAL_DAY,
    MARS_SURFACE_PRESSURE, MERCURY_CORE_MASS_FRACTION, NEPTUNE_SIDEREAL_DAY, SATURN_SIDEREAL_DAY,
    SOLAR_AGE, TITAN_CORE_DENSITY, TITAN_MASS, TITAN_METHANE_SEEN, TITAN_SURFACE_PRESSURE,
    TITAN_WATER_FRACTION, URANUS_SIDEREAL_DAY, VENUS_CORE_MASS_FRACTION, VENUS_SIDEREAL_DAY,
    VENUS_SURFACE_PRESSURE,
};
use science::energy_balance::diffusion::EARTH_SIDEREAL_DAY;
use science::habitable::{EARTH_BULK_WATER_FRACTION, MARS_BULK_WATER_FRACTION};
use science::units::{Bar, Day, Degree, EarthFlux, EarthMass, Gyr, Second, SolarMass};
use serde::{Deserialize, Serialize};
use timeline::{Code, Gas, PlanetClass, StormProfile, WindProfile};

use crate::SystemError;

/// The identifier of an archetype (`earth-like`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ArchetypeId(pub Code);

/// How an archetype sets its planet's eccentricity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Eccentricity {
    /// Uniform in the range, an input (`Definition:`).
    Range(f64, f64),
    /// The small planets' law of the system's family, whatever the
    /// planet's class, drawn again while at or above the bound: a draw.
    SmallBelow(f64),
}

impl Eccentricity {
    /// The widest eccentricity the planet may take: the range's top, or
    /// the bound (never reached).
    #[must_use]
    pub fn widest(self) -> f64 {
        match self {
            Self::Range(_, high) | Self::SmallBelow(high) => high,
        }
    }
}

/// Where an archetype is placed: the half of an archetype that the
/// system draw reads. Inside a range, mass and insolation are drawn
/// log-uniform and eccentricity uniform (`Definition:`); a fixed value
/// is a zero-width range.
#[derive(Clone, Debug, PartialEq)]
pub struct ArchetypePlacement {
    /// The orbit band.
    pub band: Band,
    /// Mass range.
    pub mass: (EarthMass, EarthMass),
    /// Eccentricity; `None` leaves it to the family's law for the class.
    pub eccentricity: Option<Eccentricity>,
    /// Axial tilt, when the archetype fixes it.
    pub obliquity: Option<Degree>,
    /// The rotation, when the archetype fixes it (#1533, #1535), whatever
    /// the date.
    pub rotation: Option<AskedRotation>,
    /// The host the archetype names; `None` leaves the star free.
    pub host: Option<Host>,
}

/// The rotation an archetype asks its planet to have now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AskedRotation {
    /// Its rotation period against the stars, unless the star's tides
    /// lock, capture or slow it past that day.
    Day(Day),
    /// Held in this spin-orbit resonance, whatever its orbit: a slow
    /// enough birth always despins to it.
    Resonance {
        /// Turns.
        spin: u32,
        /// Orbits.
        orbit: u32,
    },
}

impl AskedRotation {
    /// The asked rotation period, when a day is asked.
    #[must_use]
    pub fn day(self) -> Option<Day> {
        match self {
            Self::Day(day) => Some(day),
            Self::Resonance { .. } => None,
        }
    }
}

/// What an archetype imposes on its planet's composition: the half of an
/// archetype that the planet chain reads. `None` leaves the value drawn.
/// A value set is recorded as a `Provenance::Input` leaf in place of the
/// draw (whose sub-seed is still derived, so the other draws do not move),
/// except a CO2, N2 or NH3 factor the backward search scaled, derived from
/// its goal; `envelope_floor` only narrows the envelope draw, which stays a
/// `Provenance::Drawn` leaf.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArchetypeComposition {
    /// Core mass fraction of the planet without its water. `None` leaves a
    /// giant's moon Ganymede's (#1657).
    pub core_mass_fraction: Option<f64>,
    /// Water mass fraction of the planet without its envelope, held in
    /// its mantle: a planet that sets it formed dry, inside the ice line,
    /// and did not migrate (its migration flag is an input `false`). A
    /// moon's pinned ice share is instead, whatever its source (#1095, #1407),
    /// a layer of its own whatever its host's ice line: inside it, a share
    /// above 0 makes the flag an input `true` (#1462). A range: a
    /// zero-width one is the value, an input; a wider one is drawn within
    /// it from the asked seed.
    pub water_fraction: Option<(f64, f64)>,
    /// Density of an iron-free hydrated rock core, kg/m3
    /// (`science::eos::hydrated_silicate`), in place of the drawn mantle's
    /// rock; the archetype then sets a zero core mass fraction.
    pub rock_density: Option<f64>,
    /// Primordial hydrogen-helium envelope mass fraction of the planet.
    pub envelope_fraction: Option<f64>,
    /// Lowest primordial envelope fraction of the draw, when
    /// `envelope_fraction` is not set: the draw keeps its regime's high
    /// end and its seed, and starts at this floor, so the planet is born
    /// with an envelope its class can keep.
    pub envelope_floor: Option<f64>,
    /// Radiogenic abundance at formation, dex of the rock's own (U and Th
    /// per kilogram of its `science::heat::Rock`, `science::heat::radiogenic`;
    /// K stays the rock's): 0 is Earth's silicate's for a planet and the
    /// chondritic rock's for a giant's moon.
    pub radiogenic_abundance: Option<f64>,
    /// Whether a planet inside the ice line formed beyond it and migrated
    /// in, when water is not set: `true` makes it a water world, its
    /// water drawn in the icy bounds and all at its surface; `false`
    /// keeps it dry, its water drawn in the dry bounds. Ignored beyond the
    /// ice line, where every planet is icy, and when `water_fraction` is
    /// set, which already makes a planet dry and a moon with ice icy.
    pub migrated: Option<bool>,
    /// Factor on the CO2 formation rule (`science::volatiles::inventory`),
    /// in place of its log-normal scatter: 1 is the rule itself (legacy
    /// `co2`, `planet/inputs.rs` `InputOverrides`).
    pub co2: Option<f64>,
    /// Factor on the N2 formation rule, as [`Self::co2`] (legacy `n2`).
    pub n2: Option<f64>,
    /// Factor on the NH3 formation rule, as [`Self::co2`] (legacy `nh3`).
    pub nh3: Option<f64>,
    /// Factor on the CH4 formation rule, as [`Self::co2`] (legacy `ch4`,
    /// Titan's).
    pub ch4: Option<f64>,
    /// The methane the stars' ultraviolet is to leave in the bare air, a
    /// weight (#1372): the air solves the CH4 it outgasses backwards for
    /// it (`planet::air`, step 1), in place of the formation rule's, up to
    /// the whole CH4 of its birth inventory.
    pub methane_stock: Option<Bar>,
    /// Whether a bistable planet takes its frozen state: `Some(false)`
    /// keeps the temperate one wherever its climate also has a frozen
    /// one, `Some(true)` the frozen one wherever it exists. Sets the
    /// snowball draw to 1 or 0 (legacy `snowball`), an imposed leaf: an
    /// outcome the archetype forces, not an input.
    pub snowball: Option<bool>,
    /// The measured winds the planet blows without its star: its own, for
    /// an asked Uranus or Neptune (#1605).
    pub wind_profile: Option<WindProfile>,
    /// The storms the planet has: its own, for an asked Jupiter or Saturn
    /// (#1606).
    pub storm_profile: Option<StormProfile>,
    /// The present air the archetype promises (#1079): the planet chain
    /// scales the factors of each target until its air lands on it.
    pub targets: &'static [AirTarget],
}

/// Source: Lammer et al. 2014, MNRAS (arXiv:1401.2765), in their
/// discussion of Table 5: "for the Earth there is no evidence that it was
/// surrounded by a dense hydrogen envelope since the past 3.5 Gyr"; they
/// take that lack of an envelope as the constraint on Earth's nebula
/// (`docs/science/planet-interiors.md`, "The envelope draw"). The
/// earth-like planet's envelope, none.
const EARTH_ENVELOPE_FRACTION: f64 = 0.0;

/// Calibration: the methane an asked Titan aims at, over the methane seen
/// on Titan ([`TITAN_METHANE_SEEN`]), the user's choice of 2026-12-29
/// (#1550). At 1, under ice its haze's fallout darkens, the air of 12
/// asked Titans of 32 (seeds 1 to 32) holds the whole stock and their seas
/// are gone; 1.3 is the smallest tenth that leaves all 32 theirs. Not a
/// measurement: see "Calibration of `TITAN_STOCK_FACTOR`" in
/// `docs/science/planet-atmospheres.md`.
pub(crate) const TITAN_STOCK_FACTOR: f64 = 1.3;

/// The orbit band of an archetype.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Band {
    /// A range of the circular flux `L/a²`, as legacy.
    Insolation(EarthFlux, EarthFlux),
    /// A range of the circular flux whose top is cut at the drawn host's
    /// runaway greenhouse limit (`science::habitable::runaway_flux` at its
    /// effective temperature, divided by the mean flux factor of the
    /// archetype's widest eccentricity), so that the planet is not a
    /// runaway by the flux rule of `planet::water` (#1066). The cap reads
    /// the host alone: a planet has one source for now (`sources`). It
    /// reads the 1 M⊕ limit; a light water world can still boil below it
    /// (#596). When the cap falls below the band's low end, every try is
    /// spent and the asked archetype is refused with `NoRoom`. The
    /// placement must set its eccentricity range: a family-drawn
    /// eccentricity is unbounded, and the cap could not hold.
    BelowRunaway(EarthFlux, EarthFlux),
    /// A [`Band::BelowRunaway`] band whose low end is also raised to the
    /// circular flux at the drawn host's ice line (`L / ice_line²`), so
    /// that the planet forms inside it and stays dry (#1065). The ice line
    /// scales with the host's mass, the flux with its luminosity: a
    /// metal-poor host, brighter, put an asked super-Earth beyond the line,
    /// where it drew an icy bulk. When the floor passes the cap, the try is
    /// spent, as for [`Band::BelowRunaway`].
    Dry(EarthFlux, EarthFlux),
    /// A range of orbital periods.
    Period(Day, Day),
}

/// The host an archetype names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Host {
    /// Host mass.
    pub mass: SolarMass,
    /// Age of the system, when the archetype sets one.
    pub age: Option<Gyr>,
}

const fn mass(lo: f64, hi: f64) -> (EarthMass, EarthMass) {
    (EarthMass(lo), EarthMass(hi))
}

const fn flux(lo: f64, hi: f64) -> Band {
    Band::Insolation(EarthFlux(lo), EarthFlux(hi))
}

const fn below_runaway(lo: f64, hi: f64) -> Band {
    Band::BelowRunaway(EarthFlux(lo), EarthFlux(hi))
}

const fn dry(lo: f64, hi: f64) -> Band {
    Band::Dry(EarthFlux(lo), EarthFlux(hi))
}

const fn period(lo: f64, hi: f64) -> Band {
    Band::Period(Day(lo), Day(hi))
}

const fn day(period: Second) -> Option<AskedRotation> {
    Some(AskedRotation::Day(Day(period.0 / DAY.0)))
}

const fn host(mass: SolarMass, age: Option<Gyr>) -> Option<Host> {
    Some(Host { mass, age })
}

/// Source: `legacy-final` `archetypes/*.toml`, the 14 planet archetypes
/// by id. Moons are in [`MOONS`]. A fixed value is a
/// zero-width range.
static PLACEMENTS: [(&str, ArchetypePlacement); 14] = [
    (
        // Source: legacy-final archetypes/earth-like.toml
        "earth-like",
        ArchetypePlacement {
            band: flux(1.0, 1.0),
            mass: mass(1.0, 1.0),
            eccentricity: Some(Eccentricity::Range(0.017, 0.017)),
            obliquity: Some(Degree(23.44)),
            rotation: day(EARTH_SIDEREAL_DAY),
            host: host(G2V_MASS, Some(SOLAR_AGE)),
        },
    ),
    (
        // Source: legacy-final archetypes/hot-jupiter.toml
        "hot-jupiter",
        ArchetypePlacement {
            band: period(1.0, 5.0),
            mass: mass(100.0, 1000.0),
            eccentricity: None,
            obliquity: None,
            rotation: None,
            host: None,
        },
    ),
    (
        // Source: legacy-final archetypes/hot-neptune.toml
        "hot-neptune",
        ArchetypePlacement {
            band: period(2.0, 8.0),
            mass: mass(10.0, 30.0),
            // Source: Castro-González et al. 2024 (A&A, arXiv:2409.10517)
            // Sect. 5, after Correia et al. 2020: Neptunes at the desert's
            // edge have "e ⪅ 0.3" (GJ 436 b 0.16, Maness et al. 2007). The
            // draw is the small planets' law of the family (Van Eylen et
            // al. 2019), not the giants' long-period law its class would
            // take, which reached 0.52; solar-like, its median is 0.06,
            // the archive's 112 hot Neptunes 0.05 (Wiki study 63, § 4 and
            // § 6; issue #1100). Legacy drew it free.
            eccentricity: Some(Eccentricity::SmallBelow(0.3)),
            obliquity: None,
            rotation: None,
            host: None,
        },
    ),
    (
        // Source: legacy-final archetypes/jupiter-like.toml
        "jupiter-like",
        ArchetypePlacement {
            band: flux(0.033, 0.041),
            mass: mass(286.0, 350.0),
            eccentricity: Some(Eccentricity::Range(0.049, 0.049)),
            obliquity: Some(Degree(3.1)),
            rotation: day(JUPITER_SIDEREAL_DAY),
            host: host(G2V_MASS, Some(SOLAR_AGE)),
        },
    ),
    (
        // Source: legacy-final archetypes/lava-world.toml
        "lava-world",
        ArchetypePlacement {
            band: flux(1000.0, 3000.0),
            mass: mass(1.0, 5.0),
            eccentricity: Some(Eccentricity::Range(0.0, 0.05)),
            obliquity: None,
            rotation: None,
            host: host(K0V_MASS, None),
        },
    ),
    (
        // Source: legacy-final archetypes/mars-like.toml
        "mars-like",
        ArchetypePlacement {
            band: flux(0.431, 0.431),
            mass: mass(0.1074, 0.1074),
            eccentricity: Some(Eccentricity::Range(0.093, 0.093)),
            obliquity: Some(Degree(25.19)),
            rotation: day(MARS_SIDEREAL_DAY),
            host: host(G2V_MASS, Some(SOLAR_AGE)),
        },
    ),
    (
        // Source: legacy-final archetypes/mercury-like.toml
        "mercury-like",
        ArchetypePlacement {
            band: flux(6.0, 7.3),
            mass: mass(0.05, 0.06),
            eccentricity: Some(Eccentricity::Range(0.206, 0.206)),
            obliquity: Some(Degree(0.03)),
            // Source: 3 turns in 2 orbits, 58.65 d for 87.969 d (NASA
            // Mercury Fact Sheet): the state, not the period, since the
            // band draws the orbit.
            rotation: Some(AskedRotation::Resonance { spin: 3, orbit: 2 }),
            host: host(G2V_MASS, Some(SOLAR_AGE)),
        },
    ),
    (
        // Source: legacy-final archetypes/mini-neptune.toml, but for the
        // mass's upper bound: legacy's 12 M⊕ crossed the class line at
        // which an enveloped planet is an ice giant, Lopez & Fortney 2014's
        // ~10 M⊕ (`MINI_NEPTUNE_MAX_MASS`), which legacy did not cross by
        // its 1 to 5 % envelope pin (issue #1047).
        "mini-neptune",
        ArchetypePlacement {
            band: flux(5.0, 50.0),
            mass: mass(5.0, crate::planet::MINI_NEPTUNE_MAX_MASS),
            eccentricity: Some(Eccentricity::Range(0.0, 0.05)),
            obliquity: None,
            rotation: None,
            host: host(K2V_MASS, None),
        },
    ),
    (
        // Source: legacy-final archetypes/neptune-like.toml
        "neptune-like",
        ArchetypePlacement {
            band: flux(0.00109, 0.00113),
            mass: mass(15.5, 19.0),
            eccentricity: Some(Eccentricity::Range(0.009, 0.009)),
            obliquity: Some(Degree(28.3)),
            rotation: day(NEPTUNE_SIDEREAL_DAY),
            host: host(G2V_MASS, Some(SOLAR_AGE)),
        },
    ),
    (
        // Source: legacy-final archetypes/ocean-world.toml
        "ocean-world",
        ArchetypePlacement {
            band: below_runaway(0.9, 1.1),
            mass: mass(1.0, 3.0),
            eccentricity: Some(Eccentricity::Range(0.0, 0.05)),
            obliquity: None,
            rotation: None,
            host: host(G2V_MASS, None),
        },
    ),
    (
        // Source: legacy-final archetypes/saturn-like.toml
        "saturn-like",
        ArchetypePlacement {
            band: flux(0.010, 0.012),
            mass: mass(86.0, 105.0),
            eccentricity: Some(Eccentricity::Range(0.057, 0.057)),
            obliquity: Some(Degree(26.7)),
            rotation: day(SATURN_SIDEREAL_DAY),
            host: host(G2V_MASS, Some(SOLAR_AGE)),
        },
    ),
    (
        // Source: legacy-final archetypes/super-earth.toml
        "super-earth",
        ArchetypePlacement {
            band: dry(0.4, 1.0),
            mass: mass(2.5, 6.0),
            eccentricity: Some(Eccentricity::Range(0.0, 0.05)),
            obliquity: None,
            rotation: None,
            host: None,
        },
    ),
    (
        // Source: legacy-final archetypes/uranus-like.toml
        "uranus-like",
        ArchetypePlacement {
            band: flux(0.0024, 0.0030),
            mass: mass(13.0, 16.0),
            eccentricity: Some(Eccentricity::Range(0.046, 0.046)),
            // Source: obliquity to orbit, 97.77° (NASA Uranus Fact Sheet): the
            // spin is retrograde. Legacy, which took no tilt above 90°,
            // set its mirror image, 82.2°.
            obliquity: Some(Degree(97.77)),
            rotation: day(URANUS_SIDEREAL_DAY),
            host: host(G2V_MASS, Some(SOLAR_AGE)),
        },
    ),
    (
        // Source: legacy-final archetypes/venus-like.toml
        "venus-like",
        ArchetypePlacement {
            band: flux(1.7, 2.1),
            mass: mass(0.73, 0.90),
            eccentricity: Some(Eccentricity::Range(0.0068, 0.0068)),
            // Source: obliquity to orbit, 177.36° (NASA Venus Fact Sheet): the
            // spin is retrograde. Legacy, which took no tilt above 90°,
            // set its mirror image, 2.6°.
            obliquity: Some(Degree(177.36)),
            rotation: day(VENUS_SIDEREAL_DAY),
            host: host(G2V_MASS, Some(SOLAR_AGE)),
        },
    ),
];

/// The placement of a planet archetype; `None` for a moon or an unknown
/// id.
pub fn placement(id: &ArchetypeId) -> Option<&'static ArchetypePlacement> {
    PLACEMENTS
        .iter()
        .find(|(name, _)| *name == id.0.as_str())
        .map(|(_, placement)| placement)
}

/// How an archetype's moon formed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MoonOrigin {
    /// Grown in its giant's disc, on a prograde orbit.
    Disc,
    /// Captured, on a retrograde orbit (2c's band).
    Captured,
}

/// What a moon archetype asks of its orbit; ranges are `(lo, hi)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MoonPlacement {
    /// The giant archetype it orbits.
    pub host: &'static str,
    /// How it formed.
    pub origin: MoonOrigin,
    /// Mass.
    pub mass: (EarthMass, EarthMass),
    /// Semi-major axis, in host radii.
    pub axis_radii: (f64, f64),
    /// Eccentricity.
    pub eccentricity: (f64, f64),
    /// In a Laplace chain, not its innermost: the archetype names
    /// resonant partners inside and around it (legacy-final
    /// `[moon.resonance]`).
    pub laplace: bool,
    /// The outer partner of its 2:1 pair, its mass over the host's
    /// `(lo, hi)` (legacy-final `[moon.resonance]`, #1371): it heats the
    /// moon; the partner itself is not placed.
    pub partner: Option<(f64, f64)>,
}

const fn moon_at(
    host: &'static str,
    origin: MoonOrigin,
    m: (f64, f64),
    axis_radii: (f64, f64),
    eccentricity: (f64, f64),
    (laplace, partner): (bool, Option<(f64, f64)>),
) -> MoonPlacement {
    MoonPlacement {
        host,
        origin,
        mass: mass(m.0, m.1),
        axis_radii,
        eccentricity,
        laplace,
        partner,
    }
}

/// Source: `legacy-final` `archetypes/*.toml`, the seven moon archetypes
/// by id. A fixed value is a zero-width range.
static MOONS: [(&str, MoonPlacement); 7] = [
    (
        // Source: legacy-final archetypes/io-like.toml. Mass: Io's
        // 8.9319e22 kg = 0.0150 Earth masses (NASA Jovian satellite fact
        // sheet; JPL Solar System Dynamics, planetary satellite physical
        // parameters), +-7 %. Axis: 421 800 km over Jupiter's equatorial
        // radius 71 492 km, 5.9 radii (JPL mean orbital elements; NASA
        // Jupiter fact sheet). Eccentricity: 0.0041, forced by the
        // Laplace resonance (JPL mean orbital elements). Partner: Europa,
        // 4.80e22 / 1.8982e27 kg = 2.53e-5 of Jupiter's mass
        // (legacy io-like.toml; same sources, NASA Jupiter fact sheet).
        "io-like",
        moon_at(
            "jupiter-like",
            MoonOrigin::Disc,
            (0.014, 0.016),
            (5.8, 6.0),
            (0.004, 0.005),
            (false, Some((2.4e-5, 2.6e-5))),
        ),
    ),
    (
        // Source: legacy-final archetypes/europa-like.toml. Mass:
        // 4.7998e22 kg = 0.0080 Earth masses (same sources), +-10 %.
        // Axis: 671 100 km over 71 492 km, 9.4 radii. Eccentricity:
        // 0.009, forced by the Laplace resonance. Partner: Ganymede,
        // 1.4819e23 / 1.8982e27 kg = 7.80e-5 of Jupiter's mass
        // (legacy europa-like.toml; same sources).
        "europa-like",
        moon_at(
            "jupiter-like",
            MoonOrigin::Disc,
            (0.007, 0.009),
            (9.0, 10.0),
            (0.008, 0.01),
            (true, Some((7.5e-5, 8.1e-5))),
        ),
    ),
    (
        // Source: legacy-final archetypes/ganymede-like.toml. Mass:
        // 1.4819e23 kg = 0.0248 Earth masses (same sources), +-10 %.
        // Axis: 1 070 400 km over 71 492 km, 15.0 radii. Eccentricity:
        // 0.0013, forced by the Laplace resonance.
        "ganymede-like",
        moon_at(
            "jupiter-like",
            MoonOrigin::Disc,
            (0.022, 0.027),
            (14.0, 16.0),
            (0.001, 0.002),
            (true, None),
        ),
    ),
    (
        // Source: legacy-final archetypes/callisto-like.toml. Mass:
        // 1.0759e23 kg = 0.0180 Earth masses (same sources), +-10 %.
        // Axis: 1 882 700 km over 71 492 km, 26.3 radii. Eccentricity:
        // 0.0074 (JPL mean orbital elements).
        "callisto-like",
        moon_at(
            "jupiter-like",
            MoonOrigin::Disc,
            (0.016, 0.020),
            (25.0, 28.0),
            (0.005, 0.01),
            (false, None),
        ),
    ),
    (
        // Source: legacy-final archetypes/titan-like.toml. Mass:
        // `TITAN_MASS`, fixed: the weight of
        // its air hangs on it, and a +-10 % drawn mass spread its air
        // over a factor of 1.5. Axis: 1 221 870 km over Saturn's
        // equatorial radius 60 268 km, 20.3 radii (JPL mean orbital
        // elements; NASA Saturn fact sheet). Eccentricity: 0.0288 (JPL
        // mean orbital elements).
        "titan-like",
        moon_at(
            "saturn-like",
            MoonOrigin::Disc,
            (TITAN_MASS.0, TITAN_MASS.0),
            (18.0, 22.0),
            (0.02, 0.03),
            (false, None),
        ),
    ),
    (
        // Source: legacy-final archetypes/triton-like.toml. A Kuiper-belt
        // body Neptune captured (Agnor & Hamilton 2006,
        // doi:10.1038/nature04792). Mass: 2.139e22 kg = 0.0036 Earth
        // masses (NASA Neptunian satellite fact sheet; JPL Solar System
        // Dynamics). Axis: 354 759 km over Neptune's equatorial radius
        // 24 764 km, 14.3 radii (JPL mean orbital elements; NASA Neptune
        // fact sheet). Eccentricity: 0.000016, about circular (JPL mean
        // orbital elements).
        "triton-like",
        moon_at(
            "neptune-like",
            MoonOrigin::Captured,
            (0.003, 0.004),
            (13.0, 15.0),
            (0.0, 0.0001),
            (false, None),
        ),
    ),
    (
        // Source: legacy-final archetypes/enceladus-like.toml. Mass:
        // 1.08e20 kg = 1.8e-5 Earth masses (NASA Saturnian satellite
        // fact sheet; JPL Solar System Dynamics), +-11 %. Axis: 238 020
        // km over 60 268 km, 3.95 radii. Eccentricity: 0.0047, forced by
        // its 2:1 resonance with Dione (JPL mean orbital elements).
        // Partner: Dione, 1.095e21 / 5.683e26 kg = 1.93e-6 of Saturn's
        // mass (legacy-final enceladus-like.toml; JPL satellite
        // physical parameters; NASA Saturn fact sheet).
        "enceladus-like",
        moon_at(
            "saturn-like",
            MoonOrigin::Disc,
            (1.6e-5, 2.0e-5),
            (3.9, 4.0),
            (0.004, 0.005),
            (false, Some((1.85e-6, 2.0e-6))),
        ),
    ),
];

/// The placement of a moon archetype; `None` for any other id.
pub(crate) fn moon(id: &ArchetypeId) -> Option<&'static MoonPlacement> {
    MOONS
        .iter()
        .find(|(name, _)| *name == id.0.as_str())
        .map(|(_, moon)| moon)
}

/// `asked` with each moon replaced by its host: a host's count is the
/// larger of its own and its moons' (a moon asked twice needs two
/// hosts). A moon asked zero times asks nothing; other ids pass through.
pub(crate) fn with_moon_hosts(asked: &BTreeMap<ArchetypeId, u32>) -> BTreeMap<ArchetypeId, u32> {
    let mut out = BTreeMap::new();
    for (id, &count) in asked {
        let (key, count) = match moon(id) {
            Some(m) if count > 0 => (ArchetypeId(Code::of(m.host)), count),
            Some(_) => continue,
            None => (id.clone(), count),
        };
        let slot: &mut u32 = out.entry(key).or_default();
        *slot = (*slot).max(count);
    }
    out
}

/// The moon archetypes of copy `copy` (from 0) of `host`: those whose
/// host it is and whose asked count is above `copy`, in id order.
pub(crate) fn moons_for(
    asked: &BTreeMap<ArchetypeId, u32>,
    host: &ArchetypeId,
    copy: u32,
) -> Vec<ArchetypeId> {
    asked
        .iter()
        .filter(|(id, count)| **count > copy && moon(id).is_some_and(|m| m.host == host.0.as_str()))
        .map(|(id, _)| id.clone())
        .collect()
}

/// A present quantity of an archetype's air.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AirQuantity {
    /// The surface pressure, the sum of the weights.
    Pressure,
    /// One gas's weight (`timeline::Atmosphere`).
    Weight(Gas),
}

/// A target of an archetype's present air (Wiki study 74).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirTarget {
    /// What is aimed at.
    pub quantity: AirQuantity,
    /// Its value today on the body the archetype resembles.
    pub value: Bar,
    /// The volatile factors the search scales together, CO2, N2 or NH3 (each
    /// one the archetype sets); empty when no birth inventory reaches the
    /// target, whose outcome is then only recorded.
    pub moves: &'static [Gas],
}

/// What an archetype imposes when it imposes nothing: each entry of
/// [`COMPOSITIONS`] sets its own fields over it.
const FREE: ArchetypeComposition = ArchetypeComposition {
    core_mass_fraction: None,
    water_fraction: None,
    rock_density: None,
    envelope_fraction: None,
    envelope_floor: None,
    radiogenic_abundance: None,
    migrated: None,
    co2: None,
    n2: None,
    nh3: None,
    ch4: None,
    methane_stock: None,
    snowball: None,
    wind_profile: None,
    storm_profile: None,
    targets: &[],
};

/// Source: the compositions archetypes impose, by id, each with its
/// sources beside it; an archetype absent here draws its whole
/// composition.
///
/// The seven moons' radiogenic abundance is 0 dex (D3, #1095): the
/// chondritic value itself, L/LL's U, Th and K, as every moon of a giant
/// has (#1354, Wiki study 94). Legacy drew [0.9, 1.1], a calibration
/// without a source for its 10 %.
static COMPOSITIONS: [(&str, ArchetypeComposition); 18] = [
    (
        // Source: Jupiter's own storms (`science::giant_storms`).
        "jupiter-like",
        ArchetypeComposition {
            storm_profile: Some(StormProfile::Jupiter),
            ..FREE
        },
    ),
    (
        // Source: Saturn's own storms (`science::giant_storms`).
        "saturn-like",
        ArchetypeComposition {
            storm_profile: Some(StormProfile::Saturn),
            ..FREE
        },
    ),
    (
        // Source: Neptune's own winds (`science::giant_winds`).
        "neptune-like",
        ArchetypeComposition {
            wind_profile: Some(WindProfile::Neptune),
            ..FREE
        },
    ),
    (
        // Source: Uranus's own winds (`science::giant_winds`).
        "uranus-like",
        ArchetypeComposition {
            wind_profile: Some(WindProfile::Uranus),
            ..FREE
        },
    ),
    (
        // Earth's: its core (`EARTH_CORE_MASS_FRACTION`), its bulk water
        // (Marty 2012, `EARTH_BULK_WATER_FRACTION`, of which the surface
        // share is one Earth ocean) and no envelope. Legacy-final
        // archetypes/earth-like.toml pinned the same three.
        // Its N2 and NH3 start from the rule itself, factor 1
        // (`Definition:`), without the scatter that left its air between
        // 0.50 and 3.23 bar on seeds 1-16, and its N2 aims at Earth's
        // weight (`EARTH_N2_WEIGHT`). Its CO2 is drawn: the carbon cycle
        // sets the present CO2 whatever the inventory (study 74, #1168),
        // so its target, Earth's (`EARTH_CO2_WEIGHT`), moves no factor
        // and only records whether it is met. Legacy pinned CO2 and N2 at
        // 1 and NH3 at 0.7, a calibration on its ice ammonia of 0.01 that
        // gives 7e-3, the value `science::volatiles::ICE_NH3` now holds
        // from Biver et al. 2022, so the rule already carries it. It
        // keeps its temperate state (legacy `snowball = false`): Earth is
        // temperate today, though its climate also has a frozen state at
        // 1 AU (a snowball some 717 to 635 Ma ago, Hoffman et al. 2017,
        // doi:10.1126/sciadv.1600983). Its radiogenic abundance is
        // Earth's, 0 dex (`Definition:`, Earth's is the unit), so that its
        // internal heat is Earth's 46.7 TW (Davies & Davies 2010), not a
        // drawn abundance's; legacy pinned `radiogenic = 1.0`, the same
        // unit. Legacy's `life` is not ported.
        "earth-like",
        ArchetypeComposition {
            core_mass_fraction: Some(EARTH_CORE_MASS_FRACTION),
            water_fraction: Some((EARTH_BULK_WATER_FRACTION, EARTH_BULK_WATER_FRACTION)),
            rock_density: None,
            envelope_fraction: Some(EARTH_ENVELOPE_FRACTION),
            envelope_floor: None,
            radiogenic_abundance: Some(0.0),
            migrated: None,
            co2: None,
            n2: Some(1.0),
            nh3: Some(1.0),
            ch4: None,
            methane_stock: None,
            snowball: Some(false),
            wind_profile: None,
            storm_profile: None,
            targets: &[
                AirTarget {
                    quantity: AirQuantity::Weight(Gas::N2),
                    value: EARTH_N2_WEIGHT,
                    moves: &[Gas::N2],
                },
                AirTarget {
                    quantity: AirQuantity::Weight(Gas::Co2),
                    value: EARTH_CO2_WEIGHT,
                    moves: &[],
                },
            ],
        },
    ),
    (
        // Mars's: its core (`MARS_CORE_MASS_FRACTION`), its bulk water
        // (McCubbin et al. 2016, `MARS_BULK_WATER_FRACTION`) and no
        // envelope (legacy's `envelope_fraction = 0.0`: Mars's air is
        // 6.36 mbar, 95 % CO2, NASA Mars Fact Sheet). Drawn, its water
        // reached 64 % of its mass on some seeds, an ice world (#985).
        // Legacy-final archetypes/mars-like.toml pinned its core, no
        // envelope and 0.002 to 0.008 oceans at the surface.
        // Calibration: legacy-final archetypes/mars-like.toml's factors on
        // the CO2 and N2 rules, 0.4 and 0.3, fitted there to Mars's 6.36
        // mbar mean surface pressure (NASA Mars Fact Sheet). They still
        // apply because its rock carries its volatiles: the rock rules
        // (`ROCK_CO2`, `ROCK_N2`) are unchanged since, and its ice, the
        // surface share of a bulk water of 1e-4, adds about 1 % to the
        // CO2, though the ice rules grew. They are the search's starting
        // point: alone they gave a median of 7.7 mbar, 4.1 to 29, on seeds
        // 1-16 (20.7 drawn); the search scales both to Mars's pressure
        // (`MARS_SURFACE_PRESSURE`, study 74).
        "mars-like",
        ArchetypeComposition {
            core_mass_fraction: Some(MARS_CORE_MASS_FRACTION),
            water_fraction: Some((MARS_BULK_WATER_FRACTION, MARS_BULK_WATER_FRACTION)),
            envelope_fraction: Some(0.0),
            migrated: None,
            co2: Some(0.4),
            n2: Some(0.3),
            targets: &[AirTarget {
                quantity: AirQuantity::Pressure,
                value: MARS_SURFACE_PRESSURE,
                moves: &[Gas::Co2, Gas::N2],
            }],
            ..FREE
        },
    ),
    (
        // Mercury's core (`MERCURY_CORE_MASS_FRACTION`, Genova et al.
        // 2019 via Skinner et al. 2026), and dry: its migration flag is
        // false, so its water is drawn in the dry bounds, whose floor,
        // 1e-5, is Mercury's (Raymond et al. 2007); drawn, one in ten
        // took a water world's share at 6 to 7 Earth fluxes. Its envelope
        // stays drawn (below 0.1 Earth mass the draw gives none). Drawn,
        // its core had a median of 0.40 (#695). Legacy-final
        // archetypes/mercury-like.toml pinned 0.70, no water and no
        // envelope.
        "mercury-like",
        ArchetypeComposition {
            core_mass_fraction: Some(MERCURY_CORE_MASS_FRACTION),
            water_fraction: None,
            envelope_fraction: None,
            migrated: Some(false),
            ..FREE
        },
    ),
    (
        // Venus's core (`VENUS_CORE_MASS_FRACTION`, Skinner et al. 2026
        // after Shah et al. 2022), and dry as Mercury: its migration flag
        // is false, so its water is drawn in the dry bounds (drawn, one in
        // ten would take a water world's share). Its envelope stays
        // drawn. Legacy-final archetypes/venus-like.toml pinned 0.31, no
        // envelope and 0 to 0.001 oceans. Its CO2 and N2 start from the
        // rule itself, factor 1 (`Definition:`), and the search scales
        // both to Venus's pressure (`VENUS_SURFACE_PRESSURE`); drawn, its
        // air spanned 28 to 188 bar on seeds 1-16 (study 74).
        "venus-like",
        ArchetypeComposition {
            core_mass_fraction: Some(VENUS_CORE_MASS_FRACTION),
            water_fraction: None,
            envelope_fraction: None,
            migrated: Some(false),
            co2: Some(1.0),
            n2: Some(1.0),
            targets: &[AirTarget {
                quantity: AirQuantity::Pressure,
                value: VENUS_SURFACE_PRESSURE,
                moves: &[Gas::Co2, Gas::N2],
            }],
            ..FREE
        },
    ),
    (
        // An ocean world: water covers its whole surface, deep enough
        // that no land stands above it (Léger et al. 2004, the ocean
        // planet). Its water is a water world's, drawn in the icy bounds
        // (`planet-interiors.md`, "The draws and their bounds") and held
        // at the surface: it formed beyond the ice line and migrated in.
        // No envelope: an envelope would hide the ocean under hydrogen.
        // Legacy-final archetypes/ocean-world.toml pinned no envelope and
        // 300 to 2000 oceans, unsourced; the icy draw replaces them.
        // It keeps its temperate state: in the habitable zone its climate
        // may also have a frozen one, which would make it an ice world
        // (legacy-final archetypes/ocean-world.toml, `snowball = false`).
        // Its volatiles are drawn: no body gives its air a target, and
        // legacy's `co2 = 1.0` sat where the climate takes over from the
        // inventory, raising or lowering the CO2 by seed (study 74).
        "ocean-world",
        ArchetypeComposition {
            core_mass_fraction: None,
            water_fraction: None,
            envelope_fraction: Some(0.0),
            migrated: Some(true),
            snowball: Some(false),
            ..FREE
        },
    ),
    (
        // A super-Earth: a rocky world of several Earth masses, so without
        // an envelope (`envelope_fraction = 0.0` in legacy-final
        // archetypes/super-earth.toml), and dry, its water drawn in the
        // dry bounds (legacy: 0 to 2 oceans). Drawn, its envelope left 13
        // of 16 asked planets without a surface (#695).
        "super-earth",
        ArchetypeComposition {
            core_mass_fraction: None,
            water_fraction: None,
            envelope_fraction: Some(0.0),
            migrated: Some(false),
            ..FREE
        },
    ),
    (
        // Source: Owen & Wu 2017 (ApJ 847, 29, doi:10.3847/1538-4357/aa890a)
        // section 3.3: their initial envelopes are drawn "logarithmically
        // flat" from `X_min = 0.01` to 0.3, the form of this draw (their X
        // is envelope over core, 0.01 being 0.0099 of the planet's mass,
        // taken as equal). The draw's floor of an asked
        // mini-Neptune, in place of Lammer et al. 2014's 8.7e-4 at 5 M⊕,
        // which lies under the escape's `MIN_ENVELOPE` (issue #1100). Legacy pinned
        // 1 to 5 % (legacy-final archetypes/mini-neptune.toml).
        "mini-neptune",
        ArchetypeComposition {
            envelope_floor: Some(0.01),
            ..FREE
        },
    ),
    (
        // Ice: none, its 3.53 g/cm3 is rock and iron (Schubert, Anderson,
        // Spohn & McKinnon 2004, Interior composition, structure and dynamics
        // of the Galilean satellites, in Jupiter: the planet, satellites and
        // magnetosphere, Cambridge UP). Legacy-final archetypes/io-like.toml.
        "io-like",
        ArchetypeComposition {
            radiogenic_abundance: Some(0.0),
            water_fraction: Some((0.0, 0.0)),
            ..FREE
        },
    ),
    (
        // Ice: a water layer 80 to 170 km thick over rock, 6 to 10 % of its
        // mass (Anderson et al. 1998, doi:10.1126/science.281.5385.2019).
        // Legacy-final archetypes/europa-like.toml.
        "europa-like",
        ArchetypeComposition {
            radiogenic_abundance: Some(0.0),
            water_fraction: Some((0.06, 0.10)),
            ..FREE
        },
    ),
    (
        // Ice: water and ices about half its mass, from its 1.94 g/cm3 and
        // moment of inertia 0.311 (Schubert et al. 2004, as io-like). Legacy-
        // final archetypes/ganymede-like.toml.
        "ganymede-like",
        ArchetypeComposition {
            radiogenic_abundance: Some(0.0),
            water_fraction: Some((0.40, 0.50)),
            ..FREE
        },
    ),
    (
        // Ice: an iron-free hydrated core of `CALLISTO_CORE_DENSITY` under
        // water and ice, its share `CALLISTO_WATER_FRACTION` (Wiki study 126,
        // #1407): the core lands on the moment of inertia 0.345 ± 0.005
        // (Cascioli et al. 2026), which legacy-final
        // archetypes/callisto-like.toml's 0.45 to 0.55 of ice over an iron
        // core missed without its partial differentiation.
        "callisto-like",
        ArchetypeComposition {
            radiogenic_abundance: Some(0.0),
            core_mass_fraction: Some(0.0),
            water_fraction: Some((CALLISTO_WATER_FRACTION, CALLISTO_WATER_FRACTION)),
            rock_density: Some(CALLISTO_CORE_DENSITY.0),
            ..FREE
        },
    ),
    (
        // Ice: an iron-free hydrated core of `TITAN_CORE_DENSITY` and
        // `TITAN_CORE_RADIUS` (Petricca et al. 2025) under water and ice,
        // its share `TITAN_WATER_FRACTION`, about 0.328 (study 89, #534):
        // the core lands on the moment of inertia 0.3414 (Iess et al.
        // 2010, doi:10.1126/science.1182583), which legacy-final
        // archetypes/titan-like.toml's iron core and 0.40 to 0.50 of ice
        // missed.
        // Its N2, NH3 and CH4 factors are pinned at the rule itself, as
        // the reference Titan of `science` is fitted (ammonia share and
        // methane pulse, study 89 sections 8 to 10). Pinned, its methane
        // stock (supply less destruction over the 470 Myr pulse window)
        // still went from 0 to 1.30 bar on seeds 1-8 (#1372): its host pins
        // its star's mass and age, not its metallicity, which sets the XUV
        // and Lyman α per unit of light, so the shoreline's share and the
        // photolysis, and draws its flux in a band. So its CH4 aims at the
        // methane seen on Titan (`TITAN_METHANE_SEEN`), the factor 1 being
        // the inventory it replaces, times `TITAN_STOCK_FACTOR`, so that
        // the warmest keep their seas (#1550). Its CO2 stays drawn.
        // Its surface pressure is aimed at Titan's
        // (`TITAN_SURFACE_PRESSURE`, #1441, Wiki study 103) by moving its
        // NH3, not its N2: its nitrogen is the ammonia its interior
        // decomposes, its rock's N2 0.0045 bar, and 10 % of the N2 factor
        // moves the pressure 0.03 %. The search lands seeds 1-16 on factors
        // 0.815 to 1.135, 0.61 to 0.85 mole % of NH3 relative to the water
        // of the ice, inside the typical abundances of about 0.5 to 1 %
        // that `science::volatiles::ICE_NH3` cites (Biver et al. 2022). The
        // search stops at the top of them (`AMMONIA_FACTOR_MAX`).
        "titan-like",
        ArchetypeComposition {
            radiogenic_abundance: Some(0.0),
            core_mass_fraction: Some(0.0),
            water_fraction: Some((TITAN_WATER_FRACTION, TITAN_WATER_FRACTION)),
            rock_density: Some(TITAN_CORE_DENSITY.0),
            n2: Some(1.0),
            nh3: Some(1.0),
            ch4: Some(1.0),
            methane_stock: Some(Bar(TITAN_METHANE_SEEN.0 * TITAN_STOCK_FACTOR)),
            targets: &[AirTarget {
                quantity: AirQuantity::Pressure,
                value: TITAN_SURFACE_PRESSURE,
                moves: &[Gas::Nh3],
            }],
            ..FREE
        },
    ),
    (
        // Ice: water and ices a quarter to a third of its mass, from its 2.06
        // g/cm3 (McKinnon, Lunine & Banfield 1995, Origin and evolution of
        // Triton, in Neptune and Triton, University of Arizona Press). Legacy-
        // final archetypes/triton-like.toml.
        "triton-like",
        ArchetypeComposition {
            radiogenic_abundance: Some(0.0),
            water_fraction: Some((0.25, 0.35)),
            ..FREE
        },
    ),
    (
        // Ice: an iron-free hydrated core of `ENCELADUS_CORE_DENSITY` under
        // water and ice, its share `ENCELADUS_WATER_FRACTION` (Wiki study
        // 126, #1407): the core lands on the moment of inertia 0.335 (Iess et
        // al. 2014, doi:10.1126/science.1250551). Legacy-final
        // archetypes/enceladus-like.toml had 0.32 to 0.37 of ice.
        "enceladus-like",
        ArchetypeComposition {
            radiogenic_abundance: Some(0.0),
            core_mass_fraction: Some(0.0),
            water_fraction: Some((ENCELADUS_WATER_FRACTION, ENCELADUS_WATER_FRACTION)),
            rock_density: Some(ENCELADUS_CORE_DENSITY.0),
            ..FREE
        },
    ),
];

/// The composition an archetype imposes, a planet's or a moon's; `None`
/// when it imposes none (every value drawn) or for an unknown id.
pub fn composition(id: &ArchetypeId) -> Option<&'static ArchetypeComposition> {
    COMPOSITIONS
        .iter()
        .find(|(name, _)| *name == id.0.as_str())
        .map(|(_, composition)| composition)
}

/// Source: the spectral classes an archetype allows its drawn host,
/// counted from the coolest (`science::stellar::CLASS_BOUNDS`, Pecaut &
/// Mamajek 2013): a super-Earth keeps M, K and G hosts (up to 1.06 M☉).
/// At solar metallicity its whole band (0.4 to 1 Earth flux) then lies
/// inside the ice line (`science::orbit::ice_line`, Ida & Lin 2005)
/// through the main sequence: at 1.06 M☉ the 0.4-flux orbit reaches at
/// most 2.28 AU, against an ice line of 2.86 AU, while at the top of F
/// (1.61 M☉) it crosses the line within the first Gyr (4.09 to 5.04 AU
/// against 4.35). Beyond the ice line a planet forms icy, so an asked
/// super-Earth drew ice worlds around A and B stars (6 of 16, #695). A
/// metal-poor star is brighter: at [Fe/H] = −1 the band crosses the line
/// late in the main sequence even for a K host (0.88 M☉: 2.59 AU against
/// 2.38). Its band is therefore [`Band::Dry`], raised to the flux at the
/// ice line (#1065), which seed 8 of 16 needed.
///
/// Calibration: a hot Neptune keeps M, K, G and F hosts (up to 1.61 M☉),
/// the classes that hold every observed host. The NASA Exoplanet Archive
/// (`pscomppars`, 2026-12-08) lists 242 planets of 10 to 40 M⊕ at 2 to 8
/// days, around hosts of 0.11 to 1.49 M☉; Giacalone et al. 2022
/// (arXiv:2208.06396, Sect. 5) find Neptune-size planets this close to A stars
/// rare, stripped within about 1 Gyr. No paper gives the bound itself
/// (Wiki study 63, § 1 and § 6; issue #1100). Free, the host reached
/// 7.2 M☉ and the planet 4.5e5 Earth fluxes, boiled to a steam world.
static HOST_CLASSES: [(&str, usize); 2] = [("super-earth", 3), ("hot-neptune", 4)];

/// The classes an asked archetype's planet may end with: a try whose full
/// read gives another class is spent, as one that leaves its eccentricity
/// group is, and the asked slot ends with `NoRoom` once its tries are
/// (#1111, #1134). Without it, an asked hot Neptune that the escape stripped was
/// kept as a lava world, a runaway greenhouse or a steam world: 11 of 200
/// seeds on main 51ebd010, at 499 to 3873 Earth fluxes. A flux cap at the
/// desert's opening (830.7 S⊕ around FGK hosts, Osborn et al. 2026,
/// Sect. 6) saved only 6 of the 11 and left no room around 15 bright F
/// hosts (Wiki study 63, § 7).
///
/// The census of #1134 (seeds 1-200 each, main 7b608681, engine 51) found
/// four more archetypes ending another class: `lava-world` 48 times (47
/// volcanic worlds at 1000 to 1310 Earth fluxes, a surface short of the
/// lava's 1673 K, and 1 rocky), `ocean-world` 4 (3 frozen ice worlds, 1 steam world),
/// `venus-like` 1 (a mini-Neptune that kept its envelope) and
/// `super-earth` 60 (28 ocean worlds, 19 rocky under 1.25 R⊕, 8 volcanic
/// worlds, 5 runaway greenhouses). A super-Earth is a size, so its ocean
/// worlds are kept too: holding `super-earth` alone refused 17 of its 200
/// seeds with `NoRoom`, 13 of them ocean worlds; with both, 1 (seed 26).
/// The other archetypes always ended their own class and keep whatever
/// class their planet reaches (a choice of the user, 2026-12-08).
///
/// `hot-jupiter` joined once the Balmer-continuum escape of hosts without
/// a corona (#701, Wiki study 72) stripped 9 of its 100 asked planets
/// (seeds 1-100, engine 59) round hosts of 9 500 to 23 000 K, at 5e4 to
/// 1e6 Earth fluxes, into steam worlds and runaway greenhouses (a choice
/// of the user, 2026-12-09); García Muñoz & Schneider 2019 (§ 4) find such
/// sub-Jupiters lost closer in than KELT-9 b.
static KEPT_CLASSES: [(&str, &[PlanetClass]); 6] = [
    ("hot-jupiter", &[PlanetClass::HotJupiter]),
    ("hot-neptune", &[PlanetClass::HotNeptune]),
    ("lava-world", &[PlanetClass::LavaWorld]),
    ("ocean-world", &[PlanetClass::OceanWorld]),
    (
        "super-earth",
        &[PlanetClass::SuperEarth, PlanetClass::OceanWorld],
    ),
    ("venus-like", &[PlanetClass::RunawayGreenhouse]),
];

/// The classes an asked `id` must end with, when it names some.
pub(crate) fn kept_classes(id: &ArchetypeId) -> Option<&'static [PlanetClass]> {
    KEPT_CLASSES
        .iter()
        .find(|(name, _)| *name == id.0.as_str())
        .map(|(_, classes)| *classes)
}

/// How many spectral classes, from the coolest, the drawn host may take
/// given the asked archetypes: the fewest any of them allows, all six
/// when none bounds it. An asked host mass is not bounded (the request
/// wins, as for [`asked_host`]).
pub(crate) fn host_classes(asked: &BTreeMap<ArchetypeId, u32>) -> usize {
    asked
        .iter()
        .filter(|(_, count)| **count > 0)
        .filter_map(|(id, _)| HOST_CLASSES.iter().find(|(name, _)| *name == id.0.as_str()))
        .map(|(_, classes)| *classes)
        .min()
        .unwrap_or(crate::star::CLASSES)
}

/// The host mass and date that the asked archetypes and the request
/// settle on. Archetypes with a count of 0 are skipped; two that name
/// different host masses are refused. A mass or date the request names
/// wins over the archetypes' (a star named is honoured, whatever it
/// does to the planets asked). An archetype's age belongs to its host:
/// it is kept only when the request names no date and the host used is
/// the archetype's (no mass asked, or the same one); otherwise the date
/// is drawn as for a free system.
pub(crate) fn asked_host(
    asked: &BTreeMap<ArchetypeId, u32>,
    host_mass: Option<SolarMass>,
    present: Option<Gyr>,
) -> Result<(Option<SolarMass>, Option<Gyr>), SystemError> {
    let mut named: Option<Host> = None;
    for (id, &count) in asked {
        if count == 0 {
            continue;
        }
        let Some(placement) = placement(id) else {
            return Err(SystemError::UnknownArchetype {
                archetype: id.clone(),
            });
        };
        let Some(host) = placement.host else {
            continue;
        };
        match &mut named {
            None => named = Some(host),
            Some(first) if first.mass != host.mass => {
                return Err(SystemError::IncompatibleHost {
                    archetype: id.clone(),
                });
            }
            Some(first) => first.age = first.age.or(host.age),
        }
    }
    let age = named
        .filter(|h| host_mass.is_none_or(|mass| mass == h.mass))
        .and_then(|h| h.age);
    Ok((host_mass.or(named.map(|h| h.mass)), present.or(age)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDS: [&str; 14] = [
        "earth-like",
        "hot-jupiter",
        "hot-neptune",
        "jupiter-like",
        "lava-world",
        "mars-like",
        "mercury-like",
        "mini-neptune",
        "neptune-like",
        "ocean-world",
        "saturn-like",
        "super-earth",
        "uranus-like",
        "venus-like",
    ];

    fn id(text: &str) -> ArchetypeId {
        ArchetypeId(Code::new(text.to_string()).unwrap())
    }

    fn asked(items: &[(&str, u32)]) -> BTreeMap<ArchetypeId, u32> {
        items.iter().map(|&(n, c)| (id(n), c)).collect()
    }

    #[test]
    fn every_legacy_planet_archetype_is_placed() {
        for name in IDS {
            assert!(placement(&id(name)).is_some(), "{name}");
        }
        assert_eq!(PLACEMENTS.len(), 14);
    }

    /// Source: Lopez & Fortney 2014 (ApJ 792, 1, arXiv:1311.0329) p. 8:
    /// "there is a fundamental change in the relationship around ~10
    /// M_earth", the line from which an enveloped planet is an ice giant.
    const ICE_GIANT_LINE: f64 = 10.0;

    // Issue #1047: an asked mini-Neptune is drawn under the class line that
    // makes an enveloped planet an ice giant.
    #[test]
    fn a_mini_neptune_is_drawn_under_the_ice_giant_line() {
        let (_, high) = placement(&id("mini-neptune")).unwrap().mass;
        assert_eq!(high.0, ICE_GIANT_LINE);
    }

    #[test]
    fn earth_like_sits_at_one_earth_flux() {
        let earth = placement(&id("earth-like")).unwrap();
        assert_eq!(earth.band, flux(1.0, 1.0));
        assert_eq!(earth.mass, mass(1.0, 1.0));
        assert_eq!(earth.host.unwrap().mass, SolarMass(1.0));
        assert_eq!(earth.host.unwrap().age, Some(Gyr(4.57)));
    }

    #[test]
    fn the_listed_archetypes_alone_impose_a_composition() {
        let earth = composition(&id("earth-like")).unwrap();
        assert_eq!(earth.core_mass_fraction, Some(EARTH_CORE_MASS_FRACTION));
        assert_eq!(
            earth.water_fraction,
            Some((EARTH_BULK_WATER_FRACTION, EARTH_BULK_WATER_FRACTION))
        );
        assert_eq!(earth.envelope_fraction, Some(0.0));
        assert_eq!(earth.radiogenic_abundance, Some(0.0));
        let mars = composition(&id("mars-like")).unwrap();
        assert_eq!(mars.core_mass_fraction, Some(MARS_CORE_MASS_FRACTION));
        assert_eq!(
            mars.water_fraction,
            Some((MARS_BULK_WATER_FRACTION, MARS_BULK_WATER_FRACTION))
        );
        assert_eq!(mars.envelope_fraction, Some(0.0));
        let ocean = composition(&id("ocean-world")).unwrap();
        assert_eq!(
            (ocean.envelope_fraction, ocean.migrated),
            (Some(0.0), Some(true))
        );
        // Legacy-final archetypes/*.toml for mars-like; earth-like's NH3
        // at 1, the rule that now holds legacy's 0.7; earth-like's and
        // ocean-world's CO2 drawn and venus-like's start at 1 (study 74).
        let pins = |c: &ArchetypeComposition| (c.co2, c.n2, c.nh3, c.snowball);
        assert_eq!(pins(earth), (None, Some(1.0), Some(1.0), Some(false)));
        assert_eq!(pins(mars), (Some(0.4), Some(0.3), None, None));
        assert_eq!(pins(ocean), (None, None, None, Some(false)));
        let venus = composition(&id("venus-like")).unwrap();
        assert_eq!(pins(venus), (Some(1.0), Some(1.0), None, None));
        // #534: the asked Titan pins its N2, NH3 and CH4 at the rule.
        let titan = composition(&id("titan-like")).unwrap();
        assert_eq!(
            (titan.n2, titan.nh3, titan.ch4),
            (Some(1.0), Some(1.0), Some(1.0))
        );
        // #1441: it aims its surface pressure at Titan's through its NH3.
        assert_eq!(
            titan.targets,
            [AirTarget {
                quantity: AirQuantity::Pressure,
                value: TITAN_SURFACE_PRESSURE,
                moves: &[Gas::Nh3],
            }]
        );
        // #1372, #1550: it alone aims at a methane stock, Titan's times
        // the calibrated factor.
        for (name, c) in &COMPOSITIONS {
            let stock =
                (*name == "titan-like").then_some(Bar(TITAN_METHANE_SEEN.0 * TITAN_STOCK_FACTOR));
            assert_eq!(c.methane_stock, stock, "{name}");
        }
        // Study 74: each target's factors are ones the archetype sets.
        for (name, c) in &COMPOSITIONS {
            for target in c.targets {
                for gas in target.moves {
                    let set = match gas {
                        Gas::Co2 => c.co2,
                        Gas::N2 => c.n2,
                        Gas::Nh3 => c.nh3,
                        _ => None,
                    };
                    assert!(set.is_some(), "{name} moves {gas:?}");
                }
            }
            // The search keeps one scale per target: at most one target
            // moves factors (`planet::chain`).
            let moving = c.targets.iter().filter(|t| !t.moves.is_empty()).count();
            assert!(moving <= 1, "{name}: {moving} moving targets");
        }
        let super_earth = composition(&id("super-earth")).unwrap();
        assert_eq!(
            (super_earth.envelope_fraction, super_earth.migrated),
            (Some(0.0), Some(false))
        );
        let mercury = composition(&id("mercury-like")).unwrap();
        assert_eq!(
            (mercury.core_mass_fraction, mercury.migrated),
            (Some(MERCURY_CORE_MASS_FRACTION), Some(false))
        );
        let venus = composition(&id("venus-like")).unwrap();
        assert_eq!(
            (venus.core_mass_fraction, venus.migrated),
            (Some(VENUS_CORE_MASS_FRACTION), Some(false))
        );
        // Owen & Wu 2017 section 3.3, their initial envelopes' `X_min =
        // 0.01` (issue #1100).
        let mini_neptune = composition(&id("mini-neptune")).unwrap();
        assert_eq!(
            (mini_neptune.envelope_fraction, mini_neptune.envelope_floor),
            (None, Some(0.01))
        );
        let listed = [
            "earth-like",
            "jupiter-like",
            "mars-like",
            "mercury-like",
            "mini-neptune",
            "neptune-like",
            "ocean-world",
            "saturn-like",
            "super-earth",
            "uranus-like",
            "venus-like",
        ];
        let listed: Vec<&str> = listed.into_iter().chain(MOONS.map(|m| m.0)).collect();
        for name in IDS.iter().filter(|n| !listed.contains(n)) {
            assert!(composition(&id(name)).is_none(), "{name}");
        }
    }

    #[test]
    fn an_asked_super_earth_bounds_the_host_classes() {
        assert_eq!(host_classes(&asked(&[])), crate::star::CLASSES);
        assert_eq!(
            host_classes(&asked(&[("super-earth", 0)])),
            crate::star::CLASSES
        );
        assert_eq!(host_classes(&asked(&[("super-earth", 1)])), 3);
        assert_eq!(
            host_classes(&asked(&[("earth-like", 1), ("super-earth", 2)])),
            3
        );
    }

    // Issue #1100, Wiki study 63: a hot Neptune keeps M to F hosts and an
    // eccentricity of at most 0.3 (Castro-González et al. 2024, Sect. 5).
    #[test]
    fn an_asked_hot_neptune_keeps_a_cool_host_and_a_low_eccentricity() {
        assert_eq!(host_classes(&asked(&[("hot-neptune", 1)])), 4);
        assert_eq!(
            host_classes(&asked(&[("hot-neptune", 1), ("super-earth", 1)])),
            3
        );
        let hot_neptune = placement(&id("hot-neptune")).unwrap();
        assert_eq!(
            hot_neptune.eccentricity,
            Some(Eccentricity::SmallBelow(0.3))
        );
    }

    #[test]
    fn two_archetypes_with_different_hosts_are_refused() {
        let result = asked_host(&asked(&[("earth-like", 1), ("lava-world", 1)]), None, None);
        assert_eq!(
            result,
            Err(SystemError::IncompatibleHost {
                archetype: id("lava-world")
            })
        );
    }

    #[test]
    fn an_asked_host_mass_wins() {
        let result = asked_host(&asked(&[("earth-like", 1)]), Some(SolarMass(0.5)), None);
        assert_eq!(result, Ok((Some(SolarMass(0.5)), None)));
        let same = asked_host(&asked(&[("earth-like", 1)]), Some(SolarMass(1.0)), None);
        assert_eq!(same, Ok((Some(SolarMass(1.0)), Some(Gyr(4.57)))));
        let named = asked_host(&asked(&[("earth-like", 1)]), None, None);
        assert_eq!(named, Ok((Some(SolarMass(1.0)), Some(Gyr(4.57)))));
    }

    #[test]
    fn an_asked_date_wins() {
        let result = asked_host(&asked(&[("earth-like", 1)]), None, Some(Gyr(2.0)));
        assert_eq!(result, Ok((Some(SolarMass(1.0)), Some(Gyr(2.0)))));
    }

    #[test]
    fn a_count_of_zero_is_ignored() {
        let result = asked_host(&asked(&[("earth-like", 1), ("lava-world", 0)]), None, None);
        assert_eq!(result, Ok((Some(SolarMass(1.0)), Some(Gyr(4.57)))));
        let hostless = asked_host(&asked(&[("hot-neptune", 2)]), None, None);
        assert_eq!(hostless, Ok((None, None)));
    }

    #[test]
    fn an_unknown_id_is_refused() {
        assert!(placement(&id("nonsense")).is_none());
        let result = asked_host(&asked(&[("nonsense", 1)]), None, None);
        assert_eq!(
            result,
            Err(SystemError::UnknownArchetype {
                archetype: id("nonsense")
            })
        );
    }

    #[test]
    fn an_asked_moon_takes_its_hosts_star() {
        let result = asked_host(&with_moon_hosts(&asked(&[("titan-like", 1)])), None, None);
        assert_eq!(result, Ok((Some(G2V_MASS), Some(SOLAR_AGE))));
    }

    const MOONS: [(&str, &str, (f64, f64)); 7] = [
        ("io-like", "jupiter-like", (0.0, 0.0)),
        ("europa-like", "jupiter-like", (0.06, 0.10)),
        ("ganymede-like", "jupiter-like", (0.40, 0.50)),
        (
            "callisto-like",
            "jupiter-like",
            (CALLISTO_WATER_FRACTION, CALLISTO_WATER_FRACTION),
        ),
        (
            "titan-like",
            "saturn-like",
            (TITAN_WATER_FRACTION, TITAN_WATER_FRACTION),
        ),
        ("triton-like", "neptune-like", (0.25, 0.35)),
        (
            "enceladus-like",
            "saturn-like",
            (ENCELADUS_WATER_FRACTION, ENCELADUS_WATER_FRACTION),
        ),
    ];

    #[test]
    fn moon_archetypes_name_a_giant_host() {
        for (name, host, _) in MOONS {
            let m = moon(&id(name)).expect(name);
            assert_eq!(m.host, host, "{name}");
            assert!(placement(&id(host)).is_some(), "{name}");
            assert!(placement(&id(name)).is_none(), "{name}");
            for (lo, hi) in [m.axis_radii, m.eccentricity] {
                assert!(lo <= hi, "{name}");
            }
            assert!(m.mass.0 <= m.mass.1, "{name}");
            let origin = if name == "triton-like" {
                MoonOrigin::Captured
            } else {
                MoonOrigin::Disc
            };
            assert_eq!(m.origin, origin, "{name}");
        }
        assert_eq!(moon(&id("titan-like")).unwrap().mass, mass(0.0225, 0.0225));
        assert!(moon(&id("earth-like")).is_none());
    }

    #[test]
    fn moon_compositions_pin_earths_uranium() {
        for (name, _, water) in MOONS {
            let c = composition(&id(name)).expect(name);
            assert_eq!(c.radiogenic_abundance, Some(0.0), "{name}");
            assert_eq!(c.water_fraction, Some(water), "{name}");
            let hydrated = match name {
                "titan-like" => Some(TITAN_CORE_DENSITY.0),
                "callisto-like" => Some(CALLISTO_CORE_DENSITY.0),
                "enceladus-like" => Some(ENCELADUS_CORE_DENSITY.0),
                _ => None,
            };
            assert_eq!(c.rock_density, hydrated, "{name}");
            // The `rock_density` doc: a hydrated core holds no iron.
            if c.rock_density.is_some() {
                assert_eq!(c.core_mass_fraction, Some(0.0), "{name}");
            }
        }
    }

    #[test]
    fn moon_ids_ask_their_host() {
        let host = |items: &[(&str, u32)]| with_moon_hosts(&asked(items));
        assert_eq!(
            host(&[("io-like", 1), ("europa-like", 1)]),
            asked(&[("jupiter-like", 1)])
        );
        assert_eq!(
            host(&[("jupiter-like", 2), ("io-like", 1)]),
            asked(&[("jupiter-like", 2)])
        );
        assert_eq!(host(&[("titan-like", 2)]), asked(&[("saturn-like", 2)]));
        assert_eq!(host(&[("io-like", 0)]), asked(&[]));
        assert_eq!(host(&[("earth-like", 1)]), asked(&[("earth-like", 1)]));
    }

    #[test]
    fn moons_go_round_their_copy() {
        let a = asked(&[("jupiter-like", 2), ("io-like", 1), ("europa-like", 2)]);
        let jupiter = id("jupiter-like");
        assert_eq!(
            moons_for(&a, &jupiter, 0),
            vec![id("europa-like"), id("io-like")]
        );
        assert_eq!(moons_for(&a, &jupiter, 1), vec![id("europa-like")]);
    }

    #[test]
    fn only_europa_and_ganymede_archetypes_are_laplace() {
        for (id, moon) in &super::MOONS {
            assert_eq!(moon.laplace, matches!(*id, "europa-like" | "ganymede-like"));
        }
    }

    #[test]
    fn only_enceladus_io_and_europa_archetypes_have_a_partner() {
        for (id, moon) in &super::MOONS {
            assert_eq!(
                moon.partner.is_some(),
                matches!(*id, "enceladus-like" | "io-like" | "europa-like"),
                "{id}"
            );
        }
    }
}
