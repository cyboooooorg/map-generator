//! The terrain units of a planet's surface: what last renewed it and how
//! old it is. Ported from `legacy-final:crates/mapgen/src/planet/surface_age.rs`
//! (`terrain`, `base_terrain`) without its volatile ice (#957 leaves it
//! for a published frost cover) and its tidal episode (a moon's, T2):
//! every surface is one unit.

use super::bare::Bare;
use super::classify::liquid_node;
use super::climate::record::Climate;
use super::codes;
use super::heat::ICY_MIN_WATER;
use super::interior::InteriorError;
use science::classes::ICE_WORLD_MIN_OCEANS;
use science::habitable::OCEAN_MASS;
use science::relief::volcanoes::heat_flux;
use science::surface_age::{
    EPISODIC_SURFACE_AGE, HEAT_PIPE_SURFACE_AGE, PLATES_SURFACE_AGE, ice_lid_age_share,
    liquid_cycle_age,
};
use science::units::{Fraction, Gyr, Metre, Watt};
use timeline::{
    Code, LiquidKind, NodeId, Provenance, Renewal, TectonicRegime, Terrain, TerrainUnit, Trace,
};

/// The terrain of the bare planet `bare` under the climate `climate`, one
/// unit over the whole surface, by the first rule that holds:
///
/// - a liquid cycle under a stagnant lid: air of
///   `science::surface_age::ERODING_PRESSURE` or more over water,
///   hydrocarbons or nitrogen (nitrogen's rain is taken as Titan's
///   methane's, see `docs/science/impact-craters.md`), aged by
///   [`liquid_cycle_age`];
/// - the regime's age otherwise: [`PLATES_SURFACE_AGE`], the middle of
///   [`EPISODIC_SURFACE_AGE`] or of [`HEAT_PIPE_SURFACE_AGE`]; for a
///   stagnant lid, the planet's age, shortened over an ice crust by
///   [`ice_lid_age_share`] of its internal heat flux;
///
/// and no older than the planet.
///
/// An ice crust is legacy's (`generation::model_crust_kind`): at least
/// [`ICY_MIN_WATER`] of water and ices, at least [`ICE_WORLD_MIN_OCEANS`]
/// kept at the surface, and no liquid water there.
///
/// The renewal derives from the nodes its rule read; the age from the
/// renewal, the planet's age and the nodes its law read; the share, the whole surface, is
/// imposed.
///
/// # Errors
///
/// The errors of the trace.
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
    let cycle = if regime == TectonicRegime::Stagnant {
        from.push(liquid_node(climate));
        from.push(pressure.node());
        let cycles = matches!(
            liquid,
            Some(LiquidKind::Water | LiquidKind::Hydrocarbons | LiquidKind::Nitrogen)
        );
        cycles
            .then(|| liquid_cycle_age(*pressure.value(), *age.value()))
            .flatten()
    } else {
        None
    };
    let (renewal, years) = if let Some(years) = cycle {
        age_from.push(pressure.node());
        (Renewal::LiquidCycle, years)
    } else {
        match regime {
            TectonicRegime::Plates => (Renewal::Plates, PLATES_SURFACE_AGE),
            TectonicRegime::Episodic => (Renewal::Episodic, middle(EPISODIC_SURFACE_AGE)),
            TectonicRegime::HeatPipe => (Renewal::HeatPipe, middle(HEAT_PIPE_SURFACE_AGE)),
            _ => {
                let water = bare.drawn.water_fraction;
                let oceans = ground.water.inventory.value().0 / OCEAN_MASS.0;
                from.extend([water.node(), ground.water.inventory.node()]);
                let ice = water.value().get() >= ICY_MIN_WATER
                    && oceans >= ICE_WORLD_MIN_OCEANS
                    && liquid != Some(LiquidKind::Water);
                if ice {
                    let heat = &bare.heat;
                    let radius = bare.body.bulk().radius;
                    let flux = heat_flux(
                        Watt(
                            heat.radiogenic.value().0
                                + heat.tidal.value().0
                                + heat.secular.value().0,
                        ),
                        Metre::from(*radius.value()),
                    );
                    age_from.extend([
                        heat.radiogenic.node(),
                        heat.tidal.node(),
                        heat.secular.node(),
                        radius.node(),
                    ]);
                    (
                        Renewal::IceLid,
                        Gyr(age.value().0 * ice_lid_age_share(flux).get()),
                    )
                } else {
                    (Renewal::Formation, *age.value())
                }
            }
        }
    };
    let renewal = trace.record(Code::of(codes::TERRAIN_RENEWAL), renewal, &from)?;
    // No surface is older than its planet: a young planet's regime age
    // (Venus's, 0.55 Ga) is its own age (a bound legacy did not apply).
    let years = Gyr(years.0.min(age.value().0));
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

/// The middle of a range of ages, as legacy's `midpoint`.
fn middle([low, high]: [Gyr; 2]) -> Gyr {
    Gyr((low.0 + high.0) / 2.0)
}
