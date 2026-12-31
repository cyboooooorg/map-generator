use super::*;
use crate::fixtures::giant_fixture;
use crate::wind::{cold_winds, winds};
use science::giants::JUPITER_RADIUS;
use science::units::{EarthMass, Kelvin, Watt};
use timeline::fixtures::leaf;
use timeline::{PlanetClass, StellarSources, Trace, WindProfile};

/// The fields of `state` on `grid`.
fn laid(state: &PlanetState, grid: &Grid) -> [(FieldId, Field); 4] {
    let kind = cold_winds(state).unwrap().unwrap();
    let clouds = clouds(state, kind).unwrap();
    fields(
        &clouds,
        &winds(state, kind).unwrap(),
        &vec![None; grid.cell_count()],
        grid,
    )
}

/// `state` with a single star that gives it `equilibrium`, at the albedo the
/// timeline publishes.
fn lit(trace: &mut Trace, mut state: PlanetState, equilibrium: f64) -> PlanetState {
    let mut star = state.sources.iter().next().unwrap().clone();
    star.equilibrium = leaf(trace, "giant.light", Kelvin(equilibrium));
    state.sources = StellarSources::new(vec![star]).unwrap();
    state
}

/// Source: Jupiter's ammonia clouds and its belts, darker and browner than its
/// zones
/// (study 119 of the Wiki), for a light of 111 K at the timeline's albedo of
/// 0.3 (5.2 au from the Sun).
#[test]
fn a_jupiter_has_belts_browner_than_its_zones() {
    let mut trace = Trace::new();
    let state = giant_fixture(&mut trace, PlanetClass::GasGiant, None);
    let state = lit(&mut trace, state, 111.0);
    let grid = Grid::new(16);
    let [(_, top), red, green, blue] = laid(&state, &grid);
    let cell = |latitude: f64| {
        let (z, x) = latitude.to_radians().sin_cos();
        grid.index_of([x, 0.0, z])
    };
    // Its Equatorial Zone and its North Equatorial Belt.
    let (zone, belt) = (cell(2.0), cell(12.0));
    assert_eq!(f64::from(top.values.get_f32(zone)), 2.0);
    let ratio = |field: &Field| field.values.get_f32(belt) / field.values.get_f32(zone);
    assert!(ratio(&red.1) < 1.0);
    assert!(ratio(&blue.1) < ratio(&green.1) && ratio(&green.1) < ratio(&red.1));
}

/// Source: Jupiter radiates at 124.4 K with a heat of 5.44 W/m² of its own
/// (Guillot & Gautier 2014, arXiv:1405.3752, Table 2), 3 K apart for the
/// albedo of 0.3; its light alone would give 111 K.
#[test]
fn a_giants_own_heat_warms_its_clouds() {
    let mut trace = Trace::new();
    let state = giant_fixture(&mut trace, PlanetClass::GasGiant, None);
    let mut state = lit(&mut trace, state, 111.0);
    let area = 4.0 * std::f64::consts::PI * JUPITER_RADIUS.0.powi(2);
    state.heat.secular = leaf(&mut trace, "giant.heat", Watt(5.44 * area));
    let effective = clouds(&state, ColdWinds::Gas).unwrap().effective().0;
    assert!((effective - 124.4).abs() < 3.0, "{effective} K");
}

/// Source: hot Jupiters are the darkest giants (Sudarsky et al. 2000); an
/// ice giant is blue, with methane clouds.
#[test]
fn the_clouds_follow_the_light_and_the_class() {
    let mut trace = Trace::new();
    let grid = Grid::new(2);
    let hot = giant_fixture(&mut trace, PlanetClass::HotJupiter, None);
    let hot = lit(&mut trace, hot, 1200.0);
    let [(_, top), (_, red), _, (_, blue)] = laid(&hot, &grid);
    assert_eq!(top.values.get_f32(0), 5.0);
    assert!(red.values.get_f32(0) < blue.values.get_f32(0));

    let ice = giant_fixture(
        &mut trace,
        PlanetClass::IceGiant,
        Some(WindProfile::Neptune),
    );
    let mut ice = lit(&mut trace, ice, 47.0);
    ice.bulk.mass = leaf(&mut trace, "ice.mass", EarthMass(17.1));
    let [(_, top), (_, red), _, (_, blue)] = laid(&ice, &grid);
    assert_eq!(top.values.get_f32(0), 1.0);
    assert!(red.values.get_f32(0) < blue.values.get_f32(0));
}

#[test]
fn a_storm_of_known_colour_covers_its_band() {
    let mut trace = Trace::new();
    let state = giant_fixture(&mut trace, PlanetClass::GasGiant, None);
    let kind = cold_winds(&state).unwrap().unwrap();
    let (clouds, winds) = (clouds(&state, kind).unwrap(), winds(&state, kind).unwrap());
    let grid = Grid::new(8);
    let calm = vec![None; grid.cell_count()];
    let mut storms = calm.clone();
    storms[0] = Some(StormKind::GreatSpot);
    // Its colour is not known: the cell keeps its band's.
    storms[1] = Some(StormKind::PolarCyclone);
    let red = |storms: &[Option<StormKind>], k: usize| {
        fields(&clouds, &winds, storms, &grid)[1]
            .1
            .values
            .get_f32(k)
    };
    let spot = clouds.storm_colour(Tint::GreatSpot)[0] as f32;
    assert_eq!(red(&storms, 0), spot);
    assert_ne!(red(&calm, 0), spot);
    assert_eq!(red(&storms, 1), red(&calm, 1));
}

#[test]
fn a_giants_fields_are_the_same_on_any_number_of_threads() {
    let mut trace = Trace::new();
    let state = giant_fixture(&mut trace, PlanetClass::GasGiant, None);
    let kind = cold_winds(&state).unwrap().unwrap();
    let grid = Grid::new(32);
    let on = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads);
        pool.build().unwrap().install(|| {
            let winds = winds(&state, kind).unwrap();
            (crate::wind::fields(&winds, &grid), laid(&state, &grid))
        })
    };
    let one = on(1);
    assert_eq!(one, on(2));
    assert_eq!(one, on(7));
}
