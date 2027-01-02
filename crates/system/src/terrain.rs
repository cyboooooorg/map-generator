//! The terrain units of a planet's surface: what last renewed it and how
//! old it is. Ported from `legacy-final:crates/mapgen/src/planet/surface_age.rs`
//! (`terrain`, `base_terrain`) without its volatile ice (#957 leaves it
//! for a published frost cover): every surface is one unit, but an icy
//! moon of a Laplace chain has two, its ice lid and its tidal episode's.

use crate::Trial;
use crate::climate::record::Climate;
use crate::planet::{
    Bare, ICY_MIN_WATER, InteriorError, LABELS, ice_crust, ice_crust_bulk, internal_flux,
    liquid_node, uniform_draw,
};
use science::constants::ASTRONOMICAL_UNIT;
use science::habitable::{MARS_BULK_WATER_FRACTION, OCEAN_MASS};
use science::heat::{ICY_K2_OVER_Q, tidal};
use science::relief::volcanoes::heat_flux;
use science::surface::icy_albedo;
use science::surface_age::{
    EPISODIC_SURFACE_AGE, ERODING_PRESSURE, HEAT_PIPE_SURFACE_AGE, PLATES_SURFACE_AGE,
    eroding_ramp, ice_lid_age_share, liquid_cycle_age,
};
use science::units::{Bar, EarthRadius, Fraction, Gyr, Kilogram, Metre, WattPerSquareMetre};
use timeline::{
    Code, Heat, LiquidKind, NodeId, Provenance, Renewal, TectonicRegime, Terrain, TerrainUnit,
    Trace, Traced,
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
    /// Share of the surface the terrain unit covers: the whole surface, or
    /// a tidal episode's share and the rest.
    pub(crate) const TERRAIN_SHARE: &str = "planet.terrain.share";
    /// Albedo of the clean ice of an airless ice crust, before any
    /// fallout: its terrain units' (`science::surface::icy_albedo`) by
    /// their shares.
    pub(crate) const TERRAIN_ICE_ALBEDO: &str = "planet.terrain.ice-albedo";
}

// #985: an asked mars-like's water is under the icy bulk's threshold, so
// it never draws an ice lid.
const _: () = assert!(MARS_BULK_WATER_FRACTION < ICY_MIN_WATER);

/// Source: the eccentricity a moon's passage through Laplace-like
/// resonances pumps it to: Ganymede's, "can pump Ganymede's eccentricity
/// to ~0.07", tidal heating several hundred times today's (Showman &
/// Malhotra 1997, Icarus 127, 93, doi:10.1006/icar.1996.5669, abstract).
pub const TIDAL_EPISODE_ECCENTRICITY: f64 = 0.07;

/// Calibration: on Ganymede, its light terrain; dark materials cover
/// 35 % of its surface, nearly all the rest is light (Collins et al.
/// 2013, USGS SIM 3237); no law says why the episode stopped short of the
/// whole surface.
pub const TIDAL_EPISODE_SHARE: f64 = 0.65;

/// Calibration: on Ganymede, no law: 0.44 of 4.57 Ga is 2.0 Ga, the
/// grooved-terrain age legacy took from Zahnle et al. 2003 model A
/// (doi:10.1016/S0019-1035(03)00048-4): the paper could not be read, but
/// Pappalardo et al. 2004 cite it for a nominal age of about 2 Ga, in a
/// range from 0.4 to over 4 Ga. Every moon takes it: the rewrite has no
/// capture model (T4, #606, may replace it).
pub const TIDAL_EPISODE_AGE_SHARE: f64 = 0.44;

/// Calibration: no source: a smaller patch is not a unit.
pub const TIDAL_EPISODE_MIN_SHARE: f64 = 0.01;

/// The age and share of the unit a tidal episode left on a moon of `host`
/// of `radius` on an orbit of `a`, in a system `age` old whose ice lid is
/// `lid` old: the episode `age` times [`TIDAL_EPISODE_AGE_SHARE`] ago,
/// renewing [`TIDAL_EPISODE_SHARE`] of the surface times the share an ice
/// lid heated by the tide at [`TIDAL_EPISODE_ECCENTRICITY`] would renew.
/// `None` when the episode is no younger than the lid (Io's, Europa's) or
/// its share is under [`TIDAL_EPISODE_MIN_SHARE`].
///
/// # Errors
///
/// [`InteriorError::NotAFraction`] for a flux that is not finite.
pub(crate) fn tidal_episode(
    host: Kilogram,
    radius: Metre,
    a: Metre,
    age: Gyr,
    lid: Gyr,
) -> Result<Option<(Gyr, Fraction)>, InteriorError> {
    let episode = Gyr(age.0 * TIDAL_EPISODE_AGE_SHARE);
    if episode.0 >= lid.0 {
        return Ok(None);
    }
    let power = tidal(host, radius, a, TIDAL_EPISODE_ECCENTRICITY, ICY_K2_OVER_Q);
    let flux = heat_flux(power, radius);
    let kept = ice_lid_age_share(flux).map_err(InteriorError::NotAFraction)?;
    let share = TIDAL_EPISODE_SHARE * (1.0 - kept.get());
    Ok((share >= TIDAL_EPISODE_MIN_SHARE).then(|| {
        (
            episode,
            Fraction::new(share).expect("a share of a fraction is a fraction"),
        )
    }))
}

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

/// The age of an ice lid on a planet `age` old whose terrain draw is
/// `draw`, under the internal heat `flux`: the share of its age a
/// stagnant lid keeps ([`STAGNANT_AGE_SHARE`]), shortened by
/// [`ice_lid_age_share`].
///
/// # Errors
///
/// [`InteriorError::NotAFraction`] for a flux that is not finite.
fn ice_lid_age(age: Gyr, draw: f64, flux: WattPerSquareMetre) -> Result<Gyr, InteriorError> {
    let kept = age.0 * within(STAGNANT_AGE_SHARE, draw);
    let share = ice_lid_age_share(flux).map_err(InteriorError::NotAFraction)?;
    Ok(no_older(Gyr(kept * share.get()), age))
}

/// The tidal episode of the moon `trial` of `radius` whose ice lid is
/// `lid` old ([`tidal_episode`]); `None` out of a Laplace chain.
///
/// # Errors
///
/// Those of [`tidal_episode`].
fn episode_of(
    trial: &Trial,
    radius: EarthRadius,
    lid: Gyr,
) -> Result<Option<(Gyr, Fraction)>, InteriorError> {
    if trial.laplace.is_none() {
        return Ok(None);
    }
    tidal_episode(
        Kilogram::from(*trial.host_mass.value()),
        Metre::from(radius),
        Metre(trial.orbit.semi_major_axis.value().0 * ASTRONOMICAL_UNIT.0),
        *trial.age.value(),
        lid,
    )
}

/// The albedo of an ice crust's bare ice, with the terrain draw its age
/// read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AgedIce {
    /// The albedo of its clean ice (`planet.terrain.ice-albedo`).
    pub albedo: Traced<Fraction>,
    /// The terrain draw (`planet.terrain.draw`), which [`terrain`] reuses.
    pub draw: Traced<Fraction>,
}

/// The albedo of the ice of an airless ice crust (#560), before its
/// climate: [`icy_albedo`] of the ages [`terrain`] will give its units,
/// the lid's and its tidal episode's, by their shares. `None` when the
/// planet, of `water` share, has no ice crust whatever its climate
/// ([`ice_crust_bulk`]), or under an air of [`ERODING_PRESSURE`] or more
/// (`pressure`, the bare air's, as the old fallout reads it): its ice then
/// keeps `science::surface::ICE_ALBEDO`. The rock is the rest of the
/// planet's water share.
///
/// # Errors
///
/// The errors of the trace and of [`ice_lid_age_share`].
pub(crate) fn aged_ice(
    trial: &Trial,
    water: Traced<Fraction>,
    radius: Traced<EarthRadius>,
    heat: &Heat,
    inventory: Traced<Kilogram>,
    pressure: Traced<Bar>,
    trace: &mut Trace,
) -> Result<Option<AgedIce>, InteriorError> {
    if pressure.value().0 >= ERODING_PRESSURE.0
        || !ice_crust_bulk(
            water.value().get(),
            inventory.value().0 / OCEAN_MASS.0,
            *radius.value(),
        )
    {
        return Ok(None);
    }
    let draw = uniform_draw(trial.seed.derive(LABELS.terrain));
    let flux = internal_flux(heat, *radius.value());
    let lid = ice_lid_age(*trial.age.value(), draw, flux)?;
    let rock = Fraction::new(1.0 - water.value().get()).expect("the rest is a fraction");
    let old = icy_albedo(lid, rock).get();
    let albedo = episode_of(trial, *radius.value(), lid)?.map_or(old, |(age, share)| {
        within([old, icy_albedo(age, rock).get()], share.get())
    });
    let draw = draw_leaf(draw, trace)?;
    let mut from = vec![
        draw.node(),
        trial.age.node(),
        water.node(),
        inventory.node(),
        pressure.node(),
        radius.node(),
        heat.radiogenic.node(),
        heat.tidal.node(),
        heat.secular.node(),
    ];
    if let Some(laplace) = &trial.laplace {
        from.extend([
            laplace.node(),
            trial.host_mass.node(),
            trial.orbit.semi_major_axis.node(),
        ]);
    }
    let albedo = trace.record(
        Code::of(codes::TERRAIN_ICE_ALBEDO),
        Fraction::new(albedo).expect("a mix of albedos is a fraction"),
        &from,
    )?;
    Ok(Some(AgedIce { albedo, draw }))
}

/// Records the terrain draw `draw`.
///
/// # Errors
///
/// The errors of the trace.
fn draw_leaf(draw: f64, trace: &mut Trace) -> Result<Traced<Fraction>, InteriorError> {
    Ok(trace.leaf(
        Code::of(codes::TERRAIN_DRAW),
        Fraction::new(draw).expect("the terrain draw is a fraction"),
        Provenance::Drawn,
    )?)
}

/// The terrain of the bare planet `bare` under the climate `climate`, one
/// unit over the whole surface, by the first rule that holds (an icy moon
/// of a Laplace chain adds a tidal-episode unit, below):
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
/// An ice lid on a moon whose trial has `laplace` gains a second unit
/// when [`tidal_episode`] finds one: its share derives from the chain
/// flag, the host, the orbit and the radius, the lid keeps the rest, and
/// the larger share comes first.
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
            (Renewal::IceLid, ice_lid_age(*age.value(), draw, flux)?)
        } else {
            match regime {
                TectonicRegime::Plates => (Renewal::Plates, PLATES_SURFACE_AGE),
                TectonicRegime::Episodic => (Renewal::Episodic, at(EPISODIC_SURFACE_AGE, draw)),
                TectonicRegime::HeatPipe => (Renewal::HeatPipe, at(HEAT_PIPE_SURFACE_AGE, draw)),
                _ => {
                    let kept = age.value().0 * within(STAGNANT_AGE_SHARE, draw);
                    (Renewal::Formation, Gyr(kept))
                }
            }
        }
    };
    let renewal = trace.record(Code::of(codes::TERRAIN_RENEWAL), renewal, &from)?;
    let years = no_older(years, *age.value());
    if *renewal.value() != Renewal::Plates {
        // The draw an airless crust's albedo already read, or its leaf.
        let draw = match ground.ice {
            Some(ice) => ice.draw,
            None => draw_leaf(draw, trace)?,
        };
        age_from.push(draw.node());
    }
    age_from.splice(0..0, [renewal.node(), age.node()]);
    let lid_age = trace.record(Code::of(codes::TERRAIN_AGE), years, &age_from)?;
    let trial = &bare.trial;
    let radius = bare.body.bulk().radius;
    let episode = match &trial.laplace {
        Some(laplace) if *renewal.value() == Renewal::IceLid => {
            episode_of(trial, *radius.value(), years)?.map(|found| (laplace, found))
        }
        _ => None,
    };
    let Some((laplace, (episode_age, episode_share))) = episode else {
        let share = trace.leaf(
            Code::of(codes::TERRAIN_SHARE),
            Fraction::new(1.0).expect("1 is a fraction"),
            Provenance::Imposed,
        )?;
        return Ok(Terrain {
            units: vec![TerrainUnit {
                age: lid_age,
                share,
                renewal,
            }],
        });
    };
    let share = trace.record(
        Code::of(codes::TERRAIN_SHARE),
        episode_share,
        &[
            laplace.node(),
            trial.host_mass.node(),
            trial.orbit.semi_major_axis.node(),
            radius.node(),
        ],
    )?;
    let episode_renewal = trace.record(
        Code::of(codes::TERRAIN_RENEWAL),
        Renewal::TidalEpisode,
        &[laplace.node(), renewal.node(), lid_age.node(), age.node()],
    )?;
    let episode = TerrainUnit {
        age: trace.record(
            Code::of(codes::TERRAIN_AGE),
            episode_age,
            &[episode_renewal.node(), age.node(), laplace.node()],
        )?,
        share,
        renewal: episode_renewal,
    };
    let rest = Fraction::new(1.0 - episode_share.get()).expect("the rest is a fraction");
    let lid = TerrainUnit {
        age: lid_age,
        share: trace.record(Code::of(codes::TERRAIN_SHARE), rest, &[share.node()])?,
        renewal,
    };
    // Largest first, as legacy's `icy_estimate`.
    let mut units = vec![episode, lid];
    units.sort_by(|a, b| b.share.value().get().total_cmp(&a.share.value().get()));
    Ok(Terrain { units })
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
