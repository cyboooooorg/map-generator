//! The class of a planet: the first rule of the table that holds, read off
//! the settled planet and never fed back into it. Ported from
//! `legacy-final:crates/mapgen/src/planet/classify.rs` (`classify`,
//! `surface_class`, l.206-259) under the decisions of study 27 (the giants
//! by body kind, no radius rule for the mini-Neptune, the steam line the
//! chain already read); the table is in `docs/science/planet-interiors.md`
//! ("Classes") and `docs/science/planet-atmospheres.md` ("The chain and
//! the surface classes").
//!
//! One code path per value: the class reads `Settled.hides_surface`, the
//! climate's liquid and air, the water's runaway and inventory, and the
//! trial's mass, the one the envelope draw chose its regime on; it
//! computes only the basin capacity and the period test.

use super::envelope::MINI_NEPTUNE_MAX_MASS;
use super::enveloped::Body;
use super::interior::InteriorError;
use super::settled::Settled;
use crate::Trial;
use science::classes::{HOT_GIANT_MAX_PERIOD, SUPER_EARTH_MIN_RADIUS, basin_capacity_oceans};
use science::constants::ZERO_CELSIUS;
use science::habitable::{OCEAN_MASS, global_equivalent_layer};
use science::units::{Bar, Day, EarthMass, EarthRadius, Kelvin, Kilogram, Metre};
use science::volatiles::methane_triple_pressure;
use timeline::{Code, LiquidKind, NodeId, PlanetClass, TectonicRegime, Trace, Traced};

use super::codes;

/// Calibration: the air over which a planet in runaway is a runaway
/// greenhouse rather than a bare rock, 1 bar (Venus has 92; a runaway
/// that lost its air is a bare rock). Searched and not found: a pressure
/// that parts a runaway greenhouse from a bare rock; the published
/// criteria are the absorbed light (Goldblatt et al. 2013,
/// doi:10.1038/ngeo1892) or the distance to the star (Hamano et al.
/// 2013). Kept from legacy (study 27). Page:
/// `docs/science/planet-atmospheres.md`, "The dense air".
pub(crate) const DENSE_AIR_BAR: Bar = Bar(1.0);

/// Calibration: the least global equivalent layer of surface water
/// (`science::habitable::global_equivalent_layer`) that makes an icy
/// body's crust ice, 3 km, for the ice world class and the ice lid alike
/// (`system::planet::classify::ice_crust`, #1006). Not a published value: no paper read gives a
/// surface water at which a crust craters as ice rather than rock. It is
/// inferred from three results: an ice crust shapes the craters about
/// twice as wide as it is deep (Europa's ~8 km shell gives its ~17 km
/// craters, Silber & Johnson 2017, doi:10.1002/2017JE005456; Schenk 2002,
/// doi:10.1038/417419a, ties its 4 and 8 km transitions to warm ice at 7
/// to 8 km); a shell under 3 to 4 km keeps no central peaks (Turtle &
/// Pierazzo 2001, as Silber & Johnson report it); and a crust with 30 to
/// 40 % of ice still keeps rock-like craters (Ceres, Bland et al. 2016,
/// doi:10.1038/ngeo2743; Durham et al. 1992, doi:10.1029/92JE02326, for
/// the stiffening). 3 km is the low end of the central-peak shell: about
/// 1.1 Earth oceans on an Earth-size body, 0.3 on a Mars-size one. Page:
/// `docs/science/planet-interiors.md`, "Calibration of the ice crust's
/// surface water".
pub(crate) const ICE_CRUST_MIN_LAYER: Metre = Metre(3_000.0);

/// Calibration: least share of the mass in water and ices that makes a
/// body without an envelope icy, 0.05: it responds to tides as an icy one
/// (`system::planet::heat::tidal_kind`), and with [`ICE_CRUST_MIN_LAYER`]
/// its crust is ice (`system::planet::classify::ice_crust`, the ice world
/// class and the ice lid). Searched: a published threshold of the tidal
/// response against the composition; none found (study
/// `heat-and-composition.md` section A4). From legacy: Europa (about 8 %
/// water) is icy, Io and Earth (0.02 %) are rocky. Page:
/// `docs/science/planet-interiors.md`, "Classes" and "Calibrations of the
/// interior and the heat".
pub(crate) const ICY_MIN_WATER: f64 = 0.05;

/// Whether a body's crust is ice: at least [`ICY_MIN_WATER`] of its mass
/// in water and ices, at least [`ICE_CRUST_MIN_LAYER`] of global
/// equivalent layer in the `oceans` (Earth oceans, the inventory over
/// `OCEAN_MASS`) kept at the surface of a body of `radius`, no liquid
/// water at the surface (`liquid`), and a mean surface `temperature`
/// under water's melting point, 273.152 519 K at one atmosphere
/// (IAPWS R10-06(2009), section 1), [`ZERO_CELSIUS`] to 3 mK: a steam
/// world's or a warm body's water is no crust (#1006). The one test of
/// the ice world class and of the terrain's ice lid, so that they cannot
/// diverge (#1015).
pub(crate) fn ice_crust(
    water_fraction: f64,
    oceans: f64,
    radius: EarthRadius,
    liquid: Option<LiquidKind>,
    temperature: Kelvin,
) -> bool {
    ice_crust_bulk(water_fraction, oceans, radius)
        && liquid != Some(LiquidKind::Water)
        && temperature.0 < ZERO_CELSIUS
}

/// The part of [`ice_crust`] known before the climate: its water share and
/// its layer.
pub(crate) fn ice_crust_bulk(water_fraction: f64, oceans: f64, radius: EarthRadius) -> bool {
    let water = Kilogram(oceans * OCEAN_MASS.0);
    water_fraction >= ICY_MIN_WATER
        && global_equivalent_layer(water, radius.into()).0 >= ICE_CRUST_MIN_LAYER.0
}

/// The kind of body the chain built (legacy read the envelope share and
/// the mass instead; the chain already decides them, study 27).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BodyKind {
    /// A planet without an envelope.
    Rocky,
    /// A core under a hydrogen-helium envelope, below a giant's mass.
    MiniNeptune,
    /// A giant read in the tables.
    Giant,
}

/// What the class reads, as plain values (legacy `classify`'s inputs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ClassView {
    pub kind: BodyKind,
    /// The trial's mass, the one the envelope draw read to choose its
    /// regime (`envelope::envelope_fraction`), not the condensed bulk's.
    pub mass: EarthMass,
    /// The trial orbit's period.
    pub period: Day,
    /// `None` for a planet that kept an envelope.
    pub surface: Option<SurfaceView>,
}

/// The surface of a [`ClassView`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SurfaceView {
    /// Whether a runaway's steam hides the surface.
    pub hides_surface: bool,
    /// The final climate's liquid.
    pub liquid: Option<LiquidKind>,
    pub runaway: bool,
    /// The final climate's surface pressure.
    pub air: Bar,
    /// The water inventory, in Earth oceans.
    pub oceans: f64,
    /// What the basins hold, in Earth oceans.
    pub capacity: f64,
    /// The kept planet's water share of its mass.
    pub water_fraction: f64,
    pub regime: TectonicRegime,
    pub radius: EarthRadius,
    /// The final climate's mean surface temperature.
    pub temperature: Kelvin,
}

/// A value a rule read, to give [`classify`] the nodes of the rules up to
/// the winning one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Read {
    Mass,
    Period,
    Hides,
    Liquid,
    Runaway,
    Air,
    Oceans,
    Basin,
    WaterFraction,
    Regime,
    Radius,
    Temperature,
}

/// The class of `view`: the first rule that holds wins. "At least" and
/// "within" are `>=` and `<=`, "over" and "exceed" are `>`.
///
/// 1. a giant: a gas giant (`Giant`) or an ice giant (a `MiniNeptune` of
///    at least [`MINI_NEPTUNE_MAX_MASS`], on the trial's mass: the line
///    splits the envelope draw's regimes, which read that mass, so a
///    planet drawn an ice giant's envelope is classed one, whatever its
///    escape or its water beyond the laws leave in the bulk); hot within
///    [`HOT_GIANT_MAX_PERIOD`]: a hot Jupiter or a hot Neptune;
/// 2. a mini-Neptune: the rest of the `MiniNeptune`s;
/// 3. with a surface: a steam world, a lava world, a runaway greenhouse
///    (runaway, air over [`DENSE_AIR_BAR`]), a hydrocarbon world
///    (hydrocarbons, air over methane's triple point), an ocean world
///    (water, oceans over the basins' capacity);
/// 4. an ice world: an ice crust ([`ice_crust`]: [`ICY_MIN_WATER`] of
///    water and ices, [`ICE_CRUST_MIN_LAYER`] of surface water, no liquid
///    water and a surface under water's melting point);
/// 5. a volcanic world: the heat-pipe regime;
/// 6. a super-Earth from [`SUPER_EARTH_MIN_RADIUS`], rocky below.
#[cfg(test)]
pub(crate) fn class(view: &ClassView) -> PlanetClass {
    decide(view).0
}

/// [`class`] and what its rules read, in order.
fn decide(view: &ClassView) -> (PlanetClass, Vec<Read>) {
    let mut reads = Vec::new();
    let hot = |reads: &mut Vec<Read>| {
        reads.push(Read::Period);
        view.period.0 <= HOT_GIANT_MAX_PERIOD.0
    };
    let class = match view.kind {
        BodyKind::Giant => {
            if hot(&mut reads) {
                PlanetClass::HotJupiter
            } else {
                PlanetClass::GasGiant
            }
        }
        BodyKind::MiniNeptune => {
            reads.push(Read::Mass);
            if view.mass.0 < MINI_NEPTUNE_MAX_MASS {
                PlanetClass::MiniNeptune
            } else if hot(&mut reads) {
                PlanetClass::HotNeptune
            } else {
                PlanetClass::IceGiant
            }
        }
        BodyKind::Rocky => match &view.surface {
            Some(surface) => surface_class(surface, &mut reads),
            // A body without an envelope has a surface: nothing to read.
            None => PlanetClass::Rocky,
        },
    };
    (class, reads)
}

/// The class of a body with a surface (rules 3 to 6 of [`class`]).
fn surface_class(s: &SurfaceView, reads: &mut Vec<Read>) -> PlanetClass {
    reads.push(Read::Hides);
    if s.hides_surface {
        return PlanetClass::SteamWorld;
    }
    reads.push(Read::Liquid);
    if s.liquid == Some(LiquidKind::Lava) {
        return PlanetClass::LavaWorld;
    }
    reads.push(Read::Runaway);
    if s.runaway {
        reads.push(Read::Air);
        if s.air.0 > DENSE_AIR_BAR.0 {
            return PlanetClass::RunawayGreenhouse;
        }
    }
    if s.liquid == Some(LiquidKind::Hydrocarbons) {
        reads.push(Read::Air);
        if s.air.0 > methane_triple_pressure().0 {
            return PlanetClass::HydrocarbonWorld;
        }
    }
    if s.liquid == Some(LiquidKind::Water) {
        reads.extend([Read::Oceans, Read::Basin]);
        if s.oceans > s.capacity {
            return PlanetClass::OceanWorld;
        }
    }
    reads.push(Read::WaterFraction);
    if s.water_fraction >= ICY_MIN_WATER {
        reads.extend([Read::Oceans, Read::Radius, Read::Temperature]);
        if ice_crust(
            s.water_fraction,
            s.oceans,
            s.radius,
            s.liquid,
            s.temperature,
        ) {
            return PlanetClass::IceWorld;
        }
    }
    reads.push(Read::Regime);
    if s.regime == TectonicRegime::HeatPipe {
        return PlanetClass::VolcanicWorld;
    }
    reads.push(Read::Radius);
    if s.radius.0 >= SUPER_EARTH_MIN_RADIUS.0 {
        PlanetClass::SuperEarth
    } else {
        PlanetClass::Rocky
    }
}

/// The class of the settled planet `settled` of `trial`, recorded as
/// `planet.class` from the nodes the rules up to the winning one read.
///
/// # Errors
///
/// The errors of the trace.
pub(crate) fn classify(
    trial: &Trial,
    settled: &Settled,
    trace: &mut Trace,
) -> Result<Traced<PlanetClass>, InteriorError> {
    let body = &settled.bare.body;
    let bulk = body.bulk();
    let kind = match body {
        Body::Rocky(_) => BodyKind::Rocky,
        Body::MiniNeptune { .. } => BodyKind::MiniNeptune,
        Body::Giant(_) => BodyKind::Giant,
    };
    let surface = settled
        .climate
        .as_ref()
        .zip(settled.bare.surface.as_ref())
        .map(|(climate, ground)| SurfaceView {
            hides_surface: settled.hides_surface.is_some_and(|hides| *hides.value()),
            liquid: climate.liquid.map(|liquid| *liquid.value()),
            runaway: *ground.water.runaway.value(),
            air: *climate.atmosphere.surface_pressure.value(),
            oceans: ground.water.inventory.value().0 / OCEAN_MASS.0,
            capacity: basin_capacity_oceans(*bulk.radius.value(), *bulk.surface_gravity.value()),
            water_fraction: settled.bare.drawn.water_fraction.value().get(),
            regime: *ground.regime.value(),
            radius: *bulk.radius.value(),
            temperature: *climate.global.surface_temperature.value(),
        });
    let view = ClassView {
        kind,
        mass: *trial.mass.value(),
        period: *trial.star_orbit().period.value(),
        surface,
    };
    let (class, reads) = decide(&view);
    let mut from: Vec<NodeId> = Vec::new();
    for read in reads {
        let nodes: Vec<NodeId> = match read {
            Read::Mass => vec![trial.mass.node()],
            Read::Period => vec![trial.star_orbit().period.node()],
            Read::Hides => settled.hides_surface.iter().map(Traced::node).collect(),
            Read::Liquid => settled.climate.iter().map(liquid_node).collect(),
            Read::Runaway => settled
                .bare
                .surface
                .iter()
                .map(|s| s.water.runaway.node())
                .collect(),
            Read::Air => settled
                .climate
                .iter()
                .map(|c| c.atmosphere.surface_pressure.node())
                .collect(),
            Read::Oceans => settled
                .bare
                .surface
                .iter()
                .map(|s| s.water.inventory.node())
                .collect(),
            Read::Basin => vec![bulk.radius.node(), bulk.surface_gravity.node()],
            Read::WaterFraction => vec![settled.bare.drawn.water_fraction.node()],
            Read::Regime => settled
                .bare
                .surface
                .iter()
                .map(|s| s.regime.node())
                .collect(),
            Read::Radius => vec![bulk.radius.node()],
            Read::Temperature => settled
                .climate
                .iter()
                .map(|c| c.global.surface_temperature.node())
                .collect(),
        };
        for node in nodes {
            if !from.contains(&node) {
                from.push(node);
            }
        }
    }
    Ok(trace.record(Code::of(codes::CLASS), class, &from)?)
}

/// The node of the liquid a climate reads: the liquid's, or the climate's
/// state when there is none (as `life` does).
pub(crate) fn liquid_node(climate: &crate::climate::record::Climate) -> NodeId {
    climate
        .liquid
        .map_or(climate.global.state.node(), |liquid| liquid.node())
}
