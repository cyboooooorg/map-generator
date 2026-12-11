//! The terrain units of a planet's surface: what last renewed it and how
//! old it is. Ported from `legacy-final:crates/mapgen/src/planet/surface_age.rs`
//! (`terrain`, `base_terrain`) without its volatile ice (#957 leaves it
//! for a published frost cover) and its tidal episode (a moon's, T2):
//! every surface is one unit.

use crate::climate::record::Climate;
use crate::planet::{
    Bare, ICY_MIN_WATER, InteriorError, LABELS, ice_crust, internal_flux, liquid_node, uniform_draw,
};
use science::habitable::{MARS_BULK_WATER_FRACTION, OCEAN_MASS};
use science::surface_age::{
    EPISODIC_SURFACE_AGE, HEAT_PIPE_SURFACE_AGE, PLATES_SURFACE_AGE, eroding_ramp,
    ice_lid_age_share, liquid_cycle_age,
};
use science::units::{Fraction, Gyr};
use timeline::{
    Code, LiquidKind, NodeId, Provenance, Renewal, TectonicRegime, Terrain, TerrainUnit, Trace,
};

/// The cause codes of the terrain unit.
pub(crate) mod codes {
    /// What last renewed the surface's terrain unit: a liquid cycle, the
    /// regime, or an ice lid or the formation under a stagnant lid, from
    /// the nodes its rule read.
    pub(crate) const TERRAIN_RENEWAL: &str = "planet.terrain.renewal";
    /// Age of the terrain unit, Ga: the renewal's sourced age, or its law's
    /// (`science::surface_age`), from the renewal and the nodes the law read.
    pub(crate) const TERRAIN_AGE: &str = "planet.terrain.age";
    /// The terrain draw, uniform in (0, 1), from the `planet/terrain`
    /// sub-seed: where the unit's age falls within its renewal's range.
    pub(crate) const TERRAIN_DRAW: &str = "planet.terrain.draw";
    /// Share of the surface the terrain unit covers: the whole of it, one
    /// unit per surface.
    pub(crate) const TERRAIN_SHARE: &str = "planet.terrain.share";
}

// #985: an asked mars-like's water is under the icy bulk's threshold, so
// it never draws an ice lid.
const _: () = assert!(MARS_BULK_WATER_FRACTION < ICY_MIN_WATER);

/// Calibration: the share of its model age a stagnant lid's surface keeps,
/// rock or ice, drawn: the age that gives the surface's mean density of
/// large craters, which its oldest units set (legacy's
/// `STAGNANT_SURFACE_AGE_SHARE`, 0.7 to 0.95). The upper bound lets a
/// surface be as old as the Moon's saturated highlands, above Mercury's
/// oldest surfaces, 4.0 to 4.1 Ga, 0.90 of 4.57 Ga (Marchi et al. 2013,
/// *Nature* 499, 59, doi:10.1038/nature12280). The lower bound sits a
/// little under Mars, whose Hesperian and Amazonian plains cover 55 % of
/// it (Tanaka et al. 2014, doi:10.1016/j.pss.2013.03.006) and which
/// comes to about 0.84 by Neukum's chronology (the study on #982,
/// <https://github.com/cyboooooorg/map-generator/issues/982#issuecomment-7457942661>):
/// no source read gives a stagnant lid whose large craters are younger
/// than about 3.5 Ga.
pub const STAGNANT_AGE_SHARE: [f64; 2] = [0.80, 0.95];

/// Source: the share of [`liquid_cycle_age`] a liquid cycle's surface
/// keeps in thick air, drawn: Titan's crater retention age, 0.2 to 1 Ga
/// under 1.5 bar (Neish & Lorenz 2012, doi:10.1016/j.pss.2011.02.016),
/// over `science::surface_age::LIQUID_CYCLE_RETENTION`. Legacy's
/// `LIQUID_CYCLE_AGE_SHARE`. In thinner air the range slides to
/// [`STAGNANT_AGE_SHARE`] along [`eroding_ramp`] ([`cycle_share`]).
pub const LIQUID_CYCLE_AGE_SHARE: [f64; 2] = [0.2, 1.0];

/// The terrain of the bare planet `bare` under the climate `climate`, one
/// unit over the whole surface, by the first rule that holds:
///
/// - a liquid cycle under a stagnant lid: air of
///   `science::surface_age::ERODING_PRESSURE` or more over water,
///   hydrocarbons or nitrogen (nitrogen's rain is taken as Titan's
///   methane's, see `docs/science/impact-craters.md`), aged by
///   [`liquid_cycle_age`] times a share drawn in [`cycle_share`]:
///   [`LIQUID_CYCLE_AGE_SHARE`] in thick air, [`STAGNANT_AGE_SHARE`] at
///   `ERODING_PRESSURE`, so that the age is continuous with a dry lid's;
/// - an ice lid over an ice crust, whatever the silicate regime: the
///   planet's age times a share drawn in [`STAGNANT_AGE_SHARE`], shortened
///   by [`ice_lid_age_share`] of its internal heat flux;
/// - the regime's age otherwise: [`PLATES_SURFACE_AGE`], an age drawn in
///   [`EPISODIC_SURFACE_AGE`] or in [`HEAT_PIPE_SURFACE_AGE`]; for a
///   stagnant lid, its formation at the planet's age times a share drawn
///   in [`STAGNANT_AGE_SHARE`];
///
/// and no older than the planet. The draw is one uniform number from the
/// trial seed's `planet/terrain` sub-seed (`planet.terrain.draw`), placed
/// linearly in the renewal's range, as legacy's `params_for`; plates have
/// no range.
///
/// The ice crust is the ice world's test (`classify::ice_crust`): a bulk
/// of [`ICY_MIN_WATER`] or more of water under a thick enough layer, no
/// liquid water at the surface and a surface under water's melting point.
/// It comes before the regime (#560): 5 % of water or more is a layer of
/// water and ice about 85 km deep on a Ganymede, 600 km on an Earth, over
/// the silicates, so mantle plates do not reach the surface. Mobile ice
/// tectonics, Europa's (Kattenhorn & Prockter 2014, *Nature Geoscience*
/// 7, 762, doi:10.1038/ngeo2245), is the ice shell's, driven by its heat
/// flux, which [`ice_lid_age_share`] already reads. A liquid cycle comes
/// first: Titan's ice crust is renewed by erosion and burial.
///
/// The renewal derives from the nodes its rule read; the age from the
/// renewal, the planet's age, the draw and the nodes its law read; the
/// share, the whole surface, is imposed.
///
/// # Errors
///
/// The errors of the trace; [`InteriorError::NotAFraction`] for an input of a
/// share law that is not finite (#1185).
///
/// # Panics
///
/// When `bare` has no surface: the chain builds a climate only over one.
pub(crate) fn terrain(
    bare: &Bare,
    climate: &Climate,
    trace: &mut Trace,
) -> Result<Terrain, InteriorError> {
    let ground = bare.surface.as_ref().expect("a climate has a surface");
    let regime = *ground.regime.value();
    let age = bare.trial.age;
    let pressure = climate.atmosphere.surface_pressure;
    let liquid = climate.liquid.map(|l| *l.value());
    let mut from: Vec<NodeId> = vec![ground.regime.node()];
    let mut age_from: Vec<NodeId> = Vec::new();
    let draw = uniform_draw(bare.trial.seed.derive(LABELS.terrain));
    let cycle = if regime == TectonicRegime::Stagnant {
        from.push(liquid_node(climate));
        let cycles = matches!(
            liquid,
            Some(LiquidKind::Water | LiquidKind::Hydrocarbons | LiquidKind::Nitrogen)
        );
        if cycles {
            from.push(pressure.node());
        }
        cycles
            .then(|| liquid_cycle_age(*pressure.value(), *age.value()))
            .flatten()
    } else {
        None
    };
    let (renewal, years) = if let Some(years) = cycle {
        age_from.push(pressure.node());
        let share = cycle_share(eroding_ramp(*pressure.value()));
        (Renewal::LiquidCycle, Gyr(years.0 * within(share, draw)))
    } else {
        let kept = age.value().0 * within(STAGNANT_AGE_SHARE, draw);
        let water = bare.drawn.water_fraction;
        // The oceans as `classify` counts them (its ice world reads the
        // same `ice_crust`).
        let oceans = ground.water.inventory.value().0 / OCEAN_MASS.0;
        let radius = bare.body.bulk().radius;
        let temperature = climate.global.surface_temperature;
        from.extend([water.node(), ground.water.inventory.node()]);
        // The layer, the liquid and the melting point are read only past
        // the icy bulk, as `classify` reads the radius (a stagnant lid's
        // cycle has read the liquid already).
        if water.value().get() >= ICY_MIN_WATER {
            if regime != TectonicRegime::Stagnant {
                from.push(liquid_node(climate));
            }
            from.extend([radius.node(), temperature.node()]);
        }
        let ice = ice_crust(
            water.value().get(),
            oceans,
            *radius.value(),
            liquid,
            *temperature.value(),
        );
        if ice {
            let heat = &bare.heat;
            let flux = internal_flux(heat, *radius.value());
            age_from.extend([
                heat.radiogenic.node(),
                heat.tidal.node(),
                heat.secular.node(),
                radius.node(),
            ]);
            let share = ice_lid_age_share(flux).map_err(InteriorError::NotAFraction)?;
            (Renewal::IceLid, Gyr(kept * share.get()))
        } else {
            match regime {
                TectonicRegime::Plates => (Renewal::Plates, PLATES_SURFACE_AGE),
                TectonicRegime::Episodic => (Renewal::Episodic, at(EPISODIC_SURFACE_AGE, draw)),
                TectonicRegime::HeatPipe => (Renewal::HeatPipe, at(HEAT_PIPE_SURFACE_AGE, draw)),
                _ => (Renewal::Formation, Gyr(kept)),
            }
        }
    };
    let renewal = trace.record(Code::of(codes::TERRAIN_RENEWAL), renewal, &from)?;
    let years = no_older(years, *age.value());
    if *renewal.value() != Renewal::Plates {
        let draw = trace.leaf(
            Code::of(codes::TERRAIN_DRAW),
            Fraction::new(draw).expect("the terrain draw is a fraction"),
            Provenance::Drawn,
        )?;
        age_from.push(draw.node());
    }
    age_from.splice(0..0, [renewal.node(), age.node()]);
    let unit = TerrainUnit {
        age: trace.record(Code::of(codes::TERRAIN_AGE), years, &age_from)?,
        share: trace.leaf(
            Code::of(codes::TERRAIN_SHARE),
            Fraction::new(1.0).expect("1 is a fraction"),
            Provenance::Imposed,
        )?,
        renewal,
    };
    Ok(Terrain { units: vec![unit] })
}

/// `years`, no older than its planet's `age`: a young planet's regime
/// age (Venus's, up to 0.8 Ga) is its own age, a bound legacy did not
/// apply.
fn no_older(years: Gyr, age: Gyr) -> Gyr {
    Gyr(years.0.min(age.0))
}

/// The age at `draw` in a range of ages, linearly.
fn at([low, high]: [Gyr; 2], draw: f64) -> Gyr {
    Gyr(within([low.0, high.0], draw))
}

/// The value at `draw` in the range `[low, high]`, linearly, each bound
/// exact at its end.
fn within([low, high]: [f64; 2], draw: f64) -> f64 {
    low * (1.0 - draw) + high * draw
}

/// The range of a liquid cycle's share at `ramp` along
/// [`eroding_ramp`]: [`STAGNANT_AGE_SHARE`] at 0, where the cycle starts
/// to erode, [`LIQUID_CYCLE_AGE_SHARE`] at 1, each bound linear between.
/// Calibration, no source for the slide: it keeps the drawn age
/// continuous in pressure, as [`liquid_cycle_age`] keeps the model age.
fn cycle_share(ramp: f64) -> [f64; 2] {
    std::array::from_fn(|i| within([STAGNANT_AGE_SHARE[i], LIQUID_CYCLE_AGE_SHARE[i]], ramp))
}

#[cfg(test)]
#[path = "terrain_tests.rs"]
mod tests;
