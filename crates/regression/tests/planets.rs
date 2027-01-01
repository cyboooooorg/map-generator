//! The planets of the shared reference systems, modelled by the planet
//! chain (`system::planet`).
//!
//! Also the determinism of the draw: its pinned digests and its purity.
//!
//! One test, several named checks: nextest runs each test in its own
//! process, and every process that calls `regression::references()` draws
//! and models the eight systems again (minutes in debug). Each check
//! panics with its own name, so a failure says which one.

use std::collections::BTreeSet;
use std::f64::consts::TAU;

use regression::files::{files_under, keyframe_files};
use regression::{
    LoggedRead, Reference, canonical, digest, present_digest, reference_requests, reference_world,
    references, world_digest,
};
use science::constants::{DAY, ZERO_CELSIUS};
use science::energy_balance::diffusion::EARTH_ANGULAR_VELOCITY;
use science::energy_balance::moisture::latent_heat;
use science::escape::MIN_ENVELOPE;
use science::heat::ENVELOPED_K2_OVER_Q;
use science::orbit::{Pair, mutual_hill_spacing};
use science::stellar::{StellarError, life, main_sequence};
use science::surface::ICE_LINE_TEMPERATURE;
use science::surface::Material;
use science::surface_age::{EPISODIC_SURFACE_AGE, HEAT_PIPE_SURFACE_AGE, PLATES_SURFACE_AGE};
use science::tides;
use science::units::{
    AstronomicalUnit, EarthMass, Gyr, Kelvin, Kilogram, Metre, Pascal, Second, SolarMass, Year,
};
use science::water::TRIPLE_POINT_PRESSURE;
use serde_json::{Value, json};
use system::planet::{ALBEDO_TOLERANCE_K, Chain, STAGNANT_AGE_SHARE, is_giant, model};
use system::{
    ArchetypeId, Drawn, ENGINE_VERSION, Generated, Inputs, KEYFRAME_THRESHOLDS, Placement, Request,
    SystemError, archetype_composition, archetype_placement, draw_with, generate_with,
    marked_dates, planet_at, star_at,
};
use timeline::fixtures::earth_like_fixture;
use timeline::{
    Biosphere, BodyPath, BodyState, CauseGraph, Code, Designation, Gas, IceEdge, Keyframe,
    LiquidKind, Node, NodeId, NodeValue, NodeValueOf, Origin, PRECIPITATION_MARGIN, PlanetClass,
    PlanetState, Provenance, Renewal, SEASON_STEPS, Seed, SpinState, SystemNumber, TargetOutcome,
    TectonicRegime, Timeline, Trace, ZONAL_BANDS, ZonalClimate,
};
use world::Grid;
use world::Values;
use world::climate::{
    BAND_WIDTH, ClimateError, Forcing, SEA_ICE, TEMPERATURE_RANGE, band_value, fields, halves,
    koppen, sea_distance, seasons, steps, steps_and_rain, wetness,
};
use world::relief::sea_mask;
use world::surface::{self, MATERIAL, SNOW_SEASON, VEGETATION};

/// Definition: the index of the `earth-like` request in
/// `regression::reference_requests()` (seed 7).
const EARTH_LIKE_REFERENCE: usize = 6;

/// Definition: the tolerance on a pinned surface temperature, K, the
/// tolerance of the albedo's fixed point (`system::planet::ALBEDO_TOLERANCE_K`):
/// a change of the draw under it is not a change of the planet.
const TEMPERATURE_TOLERANCE_K: f64 = ALBEDO_TOLERANCE_K.0;

fn name(reference: &Reference, placement: &Placement) -> String {
    format!(
        "{} (seed {})",
        placement.designation,
        reference.inputs.seed.get()
    )
}

/// Every placement of every reference with its present state and the
/// cause graph of that state's keyframe, designation first.
fn planets() -> impl Iterator<
    Item = (
        usize,
        &'static Reference,
        &'static Placement,
        &'static PlanetState,
        &'static CauseGraph,
    ),
> {
    references().iter().enumerate().flat_map(|(i, r)| {
        r.drawn
            .placements
            .iter()
            .zip(r.planets())
            .map(move |(placement, (state, graph))| (i, r, placement, state, graph))
    })
}

/// The logged reads of the circular trial of `placement`: the draw
/// classified it with the same seed, mass and semi-major axis.
fn reads_of<'a>(reference: &'a Reference, placement: &Placement) -> Vec<&'a LoggedRead> {
    let mass = placement.trial.mass.value().0.to_bits();
    let axis = placement.trial.orbit.semi_major_axis.value().0.to_bits();
    reference
        .reads
        .iter()
        .filter(|r| r.seed == placement.trial.seed && r.mass_bits == mass && r.axis_bits == axis)
        .collect()
}

#[test]
fn the_reference_planets() {
    generation_is_pure_within_a_run();
    the_census_path_reads_what_generation_gives();
    pinning_the_drawn_host_keeps_every_draw();
    the_timelines_follow_the_draw();
    every_reference_planet_is_modelled();
    every_trial_seed_is_unique();
    every_moon_is_a_moon_of_its_planet();
    the_giants_chains_keep_the_solar_system_bounds();
    the_earth_like_reference_has_a_surface();
    the_asked_earth_like_reaches_both_paths();
    the_obliquity_classify_reads_is_the_placements();
    the_draw_class_is_the_state_class();
    every_reference_placement_carries_its_chain();
    the_draw_class_cites_the_chain_class();
    one_obliquity_node_per_surface_planet();
    the_chain_draws_the_rotation_once();
    the_reference_planets_are_pinned();
    living_planets_keep_their_stage();
    boiled_off_placements_end_bare();
    every_unlocked_surface_has_a_zonal_climate();
    every_held_spin_has_the_period_of_its_state();
    every_surface_has_its_terrain_units();
    every_surface_has_its_orbits_impacts();
    land_and_sea_annual_means_are_equal();
    the_map_mean_matches_the_global_mean();
    the_sea_ice_bounds_its_zone();
    the_ice_edge_is_where_the_profile_crosses_t_ice();
    the_seasonal_solve_runs_once_per_planet();
    the_diffusion_reads_the_surface_temperature();
    the_earth_like_profile();
    every_land_cell_has_a_class();
    every_land_cell_has_a_material();
    plants_only_with_modern_life();
    the_ice_shares_are_pinned();
    every_cell_has_the_biome_of_its_layers();
    every_water_sea_has_a_water_cycle();
    every_surface_says_whether_water_can_be_liquid();
    the_water_cycle_balances();
    the_water_node_cites_its_causes();
    the_settled_co2_is_the_bare_co2_plus_its_change();
    the_earth_like_water_cycle();
    two_export_widths_agree();
    a_planet_at_a_date();
    a_body_at_a_date();
    ice_giants_and_mini_neptunes_have_a_wind_profile();
    gas_giants_have_storms();
    the_star_has_a_keyframe_per_marked_date(references());
    // Last: any change of output moves it, so the contracts above fail
    // first when one breaks.
    golden_digests();
}

/// Two export widths of the reference world agree (#381, #1267): for every
/// continuous field, the area-weighted means of rasters 96 and 384 pixels
/// wide match the grid's (`stats::area_mean`) and each other, and the area
/// share above zero of the 384-pixel raster matches the grid's. Raster
/// rows are weighted by their band's area (`sin φ_top − sin φ_bottom`).
///
/// A pixel averages equal-area samples of the cells it covers, so the
/// raster's area mean is a stratified quadrature of the grid's field over
/// at least `N = 4 · cells` samples (two per mean cell side,
/// `world::project`'s `SAMPLES_PER_CELL`). Its only error is the samples
/// near cell borders; taking those errors as independent, its standard
/// deviation is about `range / √N`. The share is a quadrature too only
/// where a pixel holds one sample: at 384 pixels a pixel (about 104 km on
/// the 240 km world) is under half a cell, so it reads one cell. At 96 a
/// pixel (about 417 km) averages cells, and one mixing zero and positive
/// cells reads positive: thresholding an average is not averaging a
/// threshold, so the share is not compared there.
/// Calibration: three of those deviations, `3 · range / √N` for the mean
/// and `3 / √N` for the share (about 1.6 % and 0.016 on the 240 km
/// world); the user's choice (2026-12-11, #1267), with no published
/// bound. A constant field (zero range) keeps a floor of one f32 epsilon
/// of its mean, the rounding of `stats::area_mean`.
fn two_export_widths_agree() {
    let (world, _) = reference_world();
    let grid = world.grid();
    let cells = grid.cell_count();
    let samples = (4 * cells) as f64;
    // The share is compared at 384 only while a pixel there holds one
    // sample: `2 · (2π / 384)` radians under the mean cell side, as
    // `world::project` sizes its lattice. A larger reference planet breaks
    // it and must fail here, not inside the share.
    let cell_side = (4.0 * std::f64::consts::PI / cells as f64).sqrt();
    assert!(
        2.0 * TAU / 384.0 <= cell_side,
        "two_export_widths_agree: a 384-pixel pixel holds more than one sample"
    );
    let total: f64 = (0..cells).map(|k| grid.area(k)).sum();
    let mut checked = 0;
    for (id, field) in world.fields().filter(|(_, field)| !field.categorical) {
        let values: Vec<f32> = (0..cells).map(|k| field.values.get_f32(k)).collect();
        let (lo, hi) = values
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
        let range = f64::from(hi - lo);
        let grid_mean = f64::from(world::stats::area_mean(grid, &values));
        let grid_share = (0..cells)
            .filter(|&k| values[k] > 0.0)
            .map(|k| grid.area(k))
            .sum::<f64>()
            / total;
        let stats = |width: u32| {
            let r = world::project(world, id, width).expect("a field of the world");
            let (mut sum, mut above, mut weight) = (0.0, 0.0, 0.0);
            for j in 0..r.height {
                let top = (90.0 - 180.0 * f64::from(j) / f64::from(r.height)).to_radians();
                let bottom = (90.0 - 180.0 * f64::from(j + 1) / f64::from(r.height)).to_radians();
                let row = top.sin() - bottom.sin();
                for i in 0..r.width {
                    let v = f64::from(r.values[(j * r.width + i) as usize]);
                    sum += row * v;
                    if v > 0.0 {
                        above += row;
                    }
                    weight += row;
                }
            }
            (sum / weight, above / weight)
        };
        let (mean_a, share_a) = stats(96);
        let (mean_b, share_b) = stats(384);
        let mean_tol =
            (3.0 * range / samples.sqrt()).max(f64::from(f32::EPSILON) * grid_mean.abs());
        let share_tol = 3.0 / samples.sqrt();
        let field = id.0.as_str();
        let msg = format!(
            "two_export_widths_agree: {field}: grid ({grid_mean}, {grid_share}); \
             96 ({mean_a}, {share_a}); 384 ({mean_b}, {share_b}); tol ({mean_tol}, {share_tol})"
        );
        for (a, b) in [(mean_a, grid_mean), (mean_b, grid_mean), (mean_a, mean_b)] {
            assert!((a - b).abs() <= mean_tol, "mean: {msg}");
        }
        assert!((share_b - grid_share).abs() <= share_tol, "share: {msg}");
        checked += 1;
    }
    assert!(checked > 0, "two_export_widths_agree: no continuous field");
}

/// Every land cell of every reference planet has a Köppen class, the sea
/// has none, and a class that is not B (codes 4 to 7) sits in the group
/// the temperature reduction gives: A iff the coldest step is at least
/// 18 C, else E iff the warmest is at most 10 C, else C iff the coldest
/// is above 0 C, else D. The flat height and the `k % 2` sea are a probe
/// layout, not a world: the test checks the reduction, not a map.
fn every_land_cell_has_a_class() {
    let grid = Grid::new(CHECK_GRID);
    let mut checked = 0;
    for (_, r, placement, state, _) in planets() {
        let Ok(forcing) = Forcing::read(state) else {
            continue;
        };
        let radius = Metre::from(*state.bulk.radius.value());
        let cells = grid.cell_count();
        let height = vec![0.0_f32; cells];
        let sea: Vec<u8> = (0..cells).map(|k| (k % 2) as u8).collect();
        let (map, rain) = steps_and_rain(&forcing, &grid, radius, &height, &sea);
        let Some(rain) = rain else {
            continue;
        };
        let seasons = seasons(&map, *state.year.value()).unwrap();
        let (_, field) = koppen(
            &seasons,
            &wetness(&rain),
            &halves(&rain, &seasons.summer),
            &sea,
        );
        let Values::U8(class) = &field.values else {
            panic!("the class is u8")
        };
        let name = name(r, placement);
        for k in 0..cells {
            let code = class[k];
            if sea[k] == 1 {
                assert_eq!(code, 0, "{name}: sea cell {k} has class {code}");
                continue;
            }
            assert!(
                (1..=30).contains(&code),
                "{name}: land cell {k} has class {code}"
            );
            if (4..=7).contains(&code) {
                continue;
            }
            let cold = f64::from(seasons.coldest[k]) - ZERO_CELSIUS;
            let hot = f64::from(seasons.warmest[k]) - ZERO_CELSIUS;
            let group = if cold >= 18.0 {
                1..=3
            } else if hot <= 10.0 {
                29..=30
            } else if cold > 0.0 {
                8..=16
            } else {
                17..=28
            };
            assert!(
                group.contains(&code),
                "{name}: cell {k} (coldest {cold:.1} C, warmest {hot:.1} C) has class {code}, not in {group:?}"
            );
        }
        checked += 1;
    }
    assert!(checked > 0, "no reference planet has a water cycle");
}

/// The surface layers of `state` on the probe layout of
/// [`every_land_cell_has_a_class`] (`k % 2` sea, the land 1 m above it, no cones),
/// with the water cycle's presence: none when the reference has no zonal
/// climate or no surface.
fn probe_layers(
    state: &PlanetState,
    plants: bool,
) -> Option<(surface::Forcing, bool, surface::Layers, Vec<u8>)> {
    let grid = Grid::new(CHECK_GRID);
    let climate = Forcing::read(state).ok()?;
    let mut forcing = surface::Forcing::read(state).ok()?;
    // No reference is past the Lifeless stage: `plants` asks the layers as
    // if its biosphere were Modern.
    forcing.plants |= plants;
    let radius = Metre::from(*state.bulk.radius.value());
    let cells = grid.cell_count();
    let sea: Vec<u8> = (0..cells).map(|k| (k % 2) as u8).collect();
    // The land 1 m above the waterline.
    let height: Vec<f32> = sea.iter().map(|&s| f32::from(1 - s)).collect();
    let (map, rain) = steps_and_rain(&climate, &grid, radius, &height, &sea);
    let layers = surface::layers(
        &forcing,
        &climate,
        &grid,
        radius,
        &map,
        rain.as_ref(),
        &height,
        &sea,
        &vec![0.0_f32; cells],
    )
    .unwrap();
    Some((forcing, rain.is_some(), layers, sea))
}

fn layer<'a>(layers: &'a surface::Layers, code: &'static str) -> Option<&'a Values> {
    let id = world::FieldId(Code::of(code));
    layers
        .fields
        .iter()
        .find(|(i, _)| *i == id)
        .map(|(_, f)| &f.values)
}

/// Every land cell of a reference with a zonal climate has a material in
/// 1 to 5, the sea has 0, and the liquid layer is the state's liquid code
/// on the sea and 0 on land. Same probe layout as the class check.
fn every_land_cell_has_a_material() {
    let mut checked = 0;
    for (_, r, placement, state, _) in planets() {
        let Some((forcing, _, layers, sea)) = probe_layers(state, false) else {
            continue;
        };
        let name = name(r, placement);
        let Some(Values::U8(material)) = layer(&layers, MATERIAL) else {
            panic!("{name}: no material layer")
        };
        let Some(Values::U8(liquid)) = layer(&layers, surface::LIQUID) else {
            panic!("{name}: no liquid layer")
        };
        let code = forcing.liquid.map_or(0, surface::liquid_code);
        for (k, &s) in sea.iter().enumerate() {
            if s == 1 {
                assert_eq!(material[k], 0, "{name}: sea cell {k} has a material");
                assert_eq!(liquid[k], code, "{name}: sea cell {k} liquid");
            } else {
                assert!(
                    (1..=5).contains(&material[k]),
                    "{name}: land cell {k} has material {}",
                    material[k]
                );
                assert_eq!(liquid[k], 0, "{name}: land cell {k} has a liquid");
            }
        }
        checked += 1;
    }
    assert!(checked > 0, "no reference planet has a surface layer");
}

/// The Köppen class field of `state` on the probe layout of
/// [`every_land_cell_has_a_class`]; none without a zonal climate or a
/// water cycle.
fn probe_class(state: &PlanetState) -> Option<world::Field> {
    let grid = Grid::new(CHECK_GRID);
    let forcing = Forcing::read(state).ok()?;
    let radius = Metre::from(*state.bulk.radius.value());
    let cells = grid.cell_count();
    let height = vec![0.0_f32; cells];
    let sea: Vec<u8> = (0..cells).map(|k| (k % 2) as u8).collect();
    let (map, rain) = steps_and_rain(&forcing, &grid, radius, &height, &sea);
    let rain = rain?;
    let seasons = seasons(&map, *state.year.value()).ok()?;
    let halves = halves(&rain, &seasons.summer);
    Some(koppen(&seasons, &wetness(&rain), &halves, &sea).1)
}

/// The biome of every cell of a reference with a surface agrees with its
/// layers (study 61, § 5): a sea is named by its liquid (the probe has no
/// sea-ice field, so a water sea is ocean), the ice, salt, rock and
/// regolith by their material, and soil is a desert iff its class is BW,
/// the class's formation only under a cover of at least 0.1, else bare
/// ground. Same probe layout, with plants asked as if Modern. A
/// consistency net of the stored fields against study 61's rules, not a
/// sourced value.
fn every_cell_has_the_biome_of_its_layers() {
    use science::biome::{BARE_COVER, Biome, formation};
    use science::koppen::Class;
    let mut checked = 0;
    for (_, r, placement, state, _) in planets() {
        let Some((forcing, _, layers, sea)) = probe_layers(state, true) else {
            continue;
        };
        let name = name(r, placement);
        let body = Designation::star(SystemNumber::new(12_345).unwrap());
        let mut map = world::World::new(
            Grid::new(CHECK_GRID),
            body,
            science::units::Gyr(0.0),
            ENGINE_VERSION,
            world::ENGINE_VERSION,
        );
        for (id, field) in layers.fields.iter().cloned() {
            map.insert(id, field).unwrap();
        }
        let class = probe_class(state);
        if let Some(class) = &class {
            map.insert(
                world::FieldId(Code::of(world::climate::KOPPEN)),
                class.clone(),
            )
            .unwrap();
        }
        let (_, field) = surface::biomes(&map).unwrap();
        let Values::U8(biome) = field.values else {
            panic!("{name}: u8")
        };
        let at = |code: &'static str, k: usize| layer(&layers, code).map(|v| v.get_f32(k));
        let sea_biome = match forcing.liquid {
            Some(LiquidKind::Water) => Biome::Ocean,
            Some(LiquidKind::Hydrocarbons) => Biome::HydrocarbonSea,
            Some(LiquidKind::Nitrogen) => Biome::NitrogenSea,
            Some(LiquidKind::Lava) => Biome::LavaSea,
            _ => Biome::None,
        };
        for k in 0..sea.len() {
            let b = surface::biome_from_code(biome[k]).unwrap();
            if sea[k] == 1 {
                assert_eq!(b, sea_biome, "{name}: sea cell {k}");
                continue;
            }
            let material = at(MATERIAL, k).unwrap() as u8;
            let expected = match Material::ALL[usize::from(material) - 1] {
                Material::Ice => Some(Biome::IceSheet),
                Material::Salt => Some(Biome::SaltFlat),
                Material::Rock => Some(Biome::LavaFlows),
                Material::Regolith => Some(Biome::RegolithPlain),
                Material::Soil | Material::Sand => None,
            };
            if let Some(expected) = expected {
                assert_eq!(b, expected, "{name}: land cell {k}");
                continue;
            }
            let klass = class
                .as_ref()
                .and_then(|c| world::climate::class_from_code(c.values.get_f32(k) as u8));
            let cover = at(VEGETATION, k).map_or(0.0, f64::from);
            let expected = match klass {
                Some(Class::BWh | Class::BWk) => Biome::Desert,
                Some(c) if cover >= BARE_COVER => formation(c),
                _ => Biome::BareGround,
            };
            assert_eq!(
                b, expected,
                "{name}: soil cell {k} ({klass:?}, cover {cover})"
            );
        }
        checked += 1;
    }
    assert!(checked > 0, "no reference planet has a surface layer");
}

/// Calibration: not a source, a regression net pinned from the code's
/// output (world engine 12, #979): per reference with a water cycle, its
/// ice cells and its land cells on the probe layout of
/// [`every_land_cell_has_a_material`]. Only the earth-like reference has a
/// water cycle; before the sublimation (#979) it had 166 ice cells, and
/// 136 before system engine 27 (#955: the shortwave's O₂, CH₄ and
/// ozone's lines; re-pinned with the user's approval of 2026-12-06), and
/// 134 before system engine 38 (#989 and #727: the shortwave's PIFM
/// closure under the hemisphere's beams, `CLOUD_ALBEDO` 0.325; re-pinned
/// with the user's approval of 2026-12-06), and 128 before system engine
/// 43 (#695: earth-like's volatiles on their rule, its air 1.08 to 0.80
/// bar without forced life; its polar summer peaks at +8.8 °C instead of
/// -2.5 °C, so no snow lasts the year; re-pinned with the user's approval
/// of 2026-12-07).
const PINNED_ICE: &[(&str, usize, usize)] = &[("MGS 20230 b (seed 7)", 0, 768)];

/// The land cells whose material is ice, per reference with a water
/// cycle, match [`PINNED_ICE`]: a net on the snowpack (its melt and its
/// sublimation).
fn the_ice_shares_are_pinned() {
    let mut shares = Vec::new();
    for (_, r, placement, state, _) in planets() {
        let Some((_, true, layers, sea)) = probe_layers(state, false) else {
            continue;
        };
        let Some(Values::U8(material)) = layer(&layers, MATERIAL) else {
            continue;
        };
        let land: Vec<u8> = material
            .iter()
            .zip(&sea)
            .filter(|&(_, &s)| s == 0)
            .map(|(&m, _)| m)
            .collect();
        let ice = land
            .iter()
            .filter(|&&m| m == surface::material_code(Material::Ice))
            .count();
        shares.push((name(r, placement), ice, land.len()));
    }
    let pinned: Vec<(String, usize, usize)> = PINNED_ICE
        .iter()
        .map(|&(n, ice, land)| (n.to_owned(), ice, land))
        .collect();
    assert_eq!(
        shares, pinned,
        "the references' ice cells against their land cells"
    );
}

/// The vegetation layer exists iff the biosphere is `Modern` and the
/// planet has a water cycle; its values are in [0, 1], and the snow
/// season (present with the water cycle alone) is in [0, the window,
/// max(P, 365.25) days]. No reference is past `Lifeless`, so a second
/// pass asks the same layers as if every biosphere were Modern.
fn plants_only_with_modern_life() {
    let mut vegetated = 0;
    for (_, r, placement, state, _) in planets() {
        for asked in [false, true] {
            let Some((forcing, water, layers, _)) = probe_layers(state, asked) else {
                continue;
            };
            let name = name(r, placement);
            let modern = state
                .surface
                .as_ref()
                .is_some_and(|s| *s.life.value() == Biosphere::Modern);
            assert_eq!(forcing.plants, modern || asked, "{name}: plants");
            assert_eq!(
                layer(&layers, VEGETATION).is_some(),
                forcing.plants && water,
                "{name}: vegetation layer against life and water cycle"
            );
            assert_eq!(
                layer(&layers, SNOW_SEASON).is_some(),
                water,
                "{name}: snow season"
            );
            if let Some(Values::F32(cover)) = layer(&layers, VEGETATION) {
                assert!(
                    cover.iter().all(|c| (0.0..=1.0).contains(c)),
                    "{name}: cover"
                );
                vegetated += 1;
            }
            if let Some(Values::F32(days)) = layer(&layers, SNOW_SEASON) {
                let window = forcing.year.0.max(science::constants::JULIAN_YEAR_DAYS);
                assert!(
                    days.iter()
                        .all(|&d| (0.0..=window as f32 * 1.000_001).contains(&d)),
                    "{name}: snow season beyond the window {window}"
                );
            }
        }
    }
    assert!(vegetated > 0, "no reference planet has a water cycle");
}

/// Definition: the pinned digests of what the engines produce, each with
/// its engine version (#1177): `system`, one [`present_digest`] per
/// reference system; `world`, the [`world_digest`]. A comment line starts
/// with `#`. `mise run engine:digests` fails when a digest differs from
/// `main`'s without its engine version raised (the world's may move with
/// the system's), so an output change cannot be re-pinned without its
/// bump, which the caches key on (CLAUDE.md, Architecture). A regression
/// net, not a source.
///
/// One line per engine and platform (`std::env::consts::OS`): macOS and
/// Linux's libm differ by an ulp in places, and the first Linux run moved
/// reference 7's digest and the world's (the user chose per-platform
/// lines, 2026-12-10). Each platform checks its own lines; CI checks
/// Linux's, and prints them on a failure.
///
const ENGINE_DIGESTS: &str = include_str!("../data/engine-digests.csv");

// Before #1177 the digests covered the drawn values only, pinned in this
// file as a table: drawn with the planet model's classifier (engine 5,
// #771: the draw classifies the eccentric trial it keeps, so only spin
// periods moved, read from the final radius of that trial: giants, hot
// Jupiters and hot Neptunes by up to 2e-3; engine 4 classified the
// circular trial; before it, the stand-in classifier and spins from the
// body seed). Re-pinned for engine 6 (#796: the thresholds and the fixed
// point read the energy balance's ice extent, so references 4 and 7
// moved). Re-pinned for system engine 15 (#920: a giant drawn in Jupiter
// masses uses the ratio 317.83 instead of 317.8, so every reference that
// draws one moved). Re-pinned for system engine 48 (#1100: an asked
// hot-neptune keeps an M to F host, so reference 8's star went from 2.16
// to 1.59 M☉ and its planets moved, and its eccentricity follows the
// small planets' law under 0.3, which shifts the later draws: planet c
// is now drawn above 20 M⊕ and ends as a lava world, #1108; decided
// 2026-12-08). Re-pinned for system engine 50 (#1108: a planet of 20 to
// 30 M⊕ is an ice giant, not a gas giant, so reference 5's 28.5 M⊕ and
// reference 7's 25.1 M⊕ giants are ice giants of 3.9 and 4.2 R⊕ instead
// of 9.3 and 8.3, and reference 8's planet c a hot Neptune of 22.6 M⊕
// instead of a lava world; decided 2026-12-08). Re-pinned for system
// engine 53 (#497, Wiki study 69: the escape is divided by Erkaev et al.
// 2007's Roche-lobe factor, decided 2026-12-08): the hot Jupiters of
// references 2 and 4 and the planets of reference 8 lose more envelope,
// their radii and so their spins move (reference 8's b from 2.151 to
// 2.132 R⊕, envelope 0.54 % to 0.50 %); reference 4 now keeps another
// try for its hot Jupiter (842 M⊕ at 0.047 AU instead of 1852 M⊕ at
// 0.053 AU); reference 5's ice giant moves in the fifth digit of its
// envelope. Re-pinned for system engine 59 (#701, Wiki study 72: an
// envelope round a host without a corona loses the escape of its
// Balmer-continuum light): reference 1's hot Jupiter round a 13 800 K
// host keeps its mass to 1e-6 M⊕ but its spin moves from 1.794986 to
// 1.795052 d; reference 8's host (6 240 K today, above 7 200 K when
// young) strips the hot Neptune it kept before, so another try is kept:
// planet b is 28.59 M⊕ at 0.0463 AU instead of 13.53 M⊕ at 0.0513 AU,
// planet c 25.72 M⊕ at 0.0706 AU instead of 22.63 M⊕ at 0.0741 AU.
/// The first date of the star's timeline besides the present.
fn marked_date(r: &Reference) -> Gyr {
    let star = &r.timelines[0];
    star.keyframes
        .iter()
        .map(Keyframe::date)
        .find(|date| *date != star.present)
        .expect("the star has a marked date besides the present")
}

/// The digests of the reference systems and of the reference world match
/// the file's lines for this platform, under the current engine versions. A change of output fails
/// here: decide it on purpose, raise the engine version it belongs to,
/// then paste the lines the failure prints into the file.
fn golden_digests() {
    let system: Vec<String> = references()
        .iter()
        .enumerate()
        .map(|(index, r)| {
            let present = present_digest(r);
            if index != EARTH_LIKE_REFERENCE {
                return format!("{present:016x}");
            }
            // One `planet_at` keyframe at a marked date, so that a change
            // of the dated path moves the digest and its engine version,
            // the cached keyframes being keyed on it (#1526).
            let keyframe = planet_at(&r.drawn, &r.trace, r.timelines[1].body, marked_date(r))
                .expect("golden digests: the first planet at a marked date");
            let state = serde_json::to_value(keyframe.state()).expect("a state serialises");
            let text = format!("{present:016x}\n{}", canonical(&state));
            format!("{:016x}", timeline::fnv1a64(text.as_bytes()))
        })
        .collect();
    let os = std::env::consts::OS;
    let expected = format!(
        "system,{},{os},{}\nworld,{},{os},{:016x}\n",
        system::ENGINE_VERSION.0,
        system.join(" "),
        world::ENGINE_VERSION.0,
        world_digest()
    );
    let pinned: String = ENGINE_DIGESTS
        .lines()
        .filter(|line| !line.starts_with('#') && line.split(',').nth(2) == Some(os))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(
        pinned, expected,
        "golden digests: paste into crates/regression/data/engine-digests.csv:\n{expected}"
    );
}

/// Generation is a pure function of its inputs: generating the first
/// reference request again, with the planet model's `Chain` instead of
/// the logging classifier around it, gives the digest and the timelines
/// of the shared build. A failure names the first differing body and
/// field.
fn generation_is_pure_within_a_run() {
    let request = &reference_requests()[0];
    let again = generate_with(request, Chain).unwrap();
    assert_eq!(
        digest(&again.drawn),
        digest(&references()[0].drawn),
        "purity"
    );
    if let Some(difference) = timelines_difference(&again.timelines, &references()[0].timelines) {
        panic!("purity: {difference}");
    }
}

/// The escape census's path (`draw_with` then `model`, without the moons,
/// #1387) gives every value the census reads as `generate_with` does: the
/// star's mass and temperature, each planet's trial mass, orbit and
/// radius. The moons never move them (#1391). Every reference is drawn
/// again: `moons::draw` rewrites the stored placements (their spin), so
/// they are not the census's, and a moon gone by the present (tidal
/// migration) could move a planet of a system left without moons.
fn the_census_path_reads_what_generation_gives() {
    let star_reads = |drawn: &Drawn| {
        (
            drawn.star.mass.value().0.to_bits(),
            drawn.star.effective_temperature.value().0.to_bits(),
        )
    };
    let planet_reads = |placement: &Placement, state: &PlanetState| {
        (
            placement.trial.mass.value().0.to_bits(),
            state.orbit.semi_major_axis.value().0.to_bits(),
            state.orbit.period.value().0.to_bits(),
            state.bulk.radius.value().0.to_bits(),
        )
    };
    for r in references() {
        let mut trace = Trace::new();
        let drawn = draw_with(&r.inputs, &mut trace, Chain).unwrap();
        assert_eq!(
            star_reads(&drawn),
            star_reads(&r.drawn),
            "census path: the star of seed {:?}",
            r.inputs.seed
        );
        assert_eq!(
            drawn.placements.len(),
            r.drawn.placements.len(),
            "census path: the placements of seed {:?}",
            r.inputs.seed
        );
        let generated = r.drawn.placements.iter().zip(r.planets());
        for (placement, (stored, (state, _))) in drawn.placements.iter().zip(generated) {
            let census = model(placement, &mut trace).unwrap();
            assert_eq!(
                planet_reads(placement, &census),
                planet_reads(stored, state),
                "census path: {} drifts from generate_with",
                name(r, placement)
            );
        }
    }
}

/// One sub-seed per drawn value (#473): asking the first reference's
/// host for the mass it drew leaves every drawn value of the system
/// unchanged, its metallicity, age, family and each planet's mass, orbit,
/// spin and fluxes, since the star still draws the value it is asked
/// and each later draw keeps its own stream.
fn pinning_the_drawn_host_keeps_every_draw() {
    let mut request = reference_requests()[0].clone();
    let Request::System(system) = &mut request.request else {
        panic!("the reference requests are systems");
    };
    assert_eq!(system.host_mass, None, "the first reference draws its host");
    system.host_mass = Some(*references()[0].drawn.star.mass.value());
    let pinned = generate_with(&request, Chain).unwrap();
    assert_eq!(
        digest(&pinned.drawn),
        digest(&references()[0].drawn),
        "pinning the drawn host"
    );
}

/// Definition: the relative tolerance of a flux ratio against the ratio
/// of two luminosities, 1e-12: the roundings of the products between.
const FLUX_RATIO_TOLERANCE: f64 = 1e-12;

/// The star's timeline holds a keyframe per marked date plus the present's (#1526).
fn the_star_has_a_keyframe_per_marked_date(references: &[Reference]) {
    for reference in references {
        let star = &reference.timelines[0];
        let BodyState::Star(state) = star.present_keyframe().unwrap().1.state() else {
            panic!()
        };
        let mut expected = marked_dates(
            *state.mass.value(),
            *state.metallicity.value(),
            KEYFRAME_THRESHOLDS,
        )
        .unwrap();
        expected.retain(|date| date.0.to_bits() != star.present.0.to_bits());
        expected.push(star.present);
        expected.sort_by(|a, b| a.0.total_cmp(&b.0));
        let dates: Vec<Gyr> = star.keyframes.iter().map(Keyframe::date).collect();
        assert_eq!(dates, expected);
        // A keyframe's state holds the node ids of its own graph: compare values.
        let drawn = &reference.drawn.star;
        assert_eq!(state.luminosity.value(), drawn.luminosity.value());
        assert_eq!(state.radius.value(), drawn.radius.value());
        assert_eq!(
            state.effective_temperature.value(),
            drawn.effective_temperature.value()
        );
        // `star_at` and the draw's keyframes are one path.
        let middle = &star.keyframes[star.keyframes.len() / 2];
        let again = star_at(&reference.drawn, &reference.trace, middle.date()).unwrap();
        let (BodyState::Star(a), BodyState::Star(b)) = (again.state(), middle.state()) else {
            panic!()
        };
        assert_eq!(a.luminosity.value(), b.luminosity.value());
        assert_eq!(a.radius.value(), b.radius.value());
        let before = star_at(&reference.drawn, &reference.trace, Gyr(-1.0)).unwrap_err();
        assert!(
            matches!(
                before,
                SystemError::Stellar(StellarError::BeforeZams { .. })
            ),
            "{before:?}"
        );
        let after = star_at(&reference.drawn, &reference.trace, Gyr(1e3)).unwrap_err();
        assert!(
            matches!(after, SystemError::Stellar(StellarError::AfterTams { .. })),
            "{after:?}"
        );
        assert_eq!(
            star_at(&reference.drawn, &reference.trace, Gyr(f64::NAN)).unwrap_err(),
            SystemError::NotANumber { input: "date" }
        );
        assert!(star.keyframes.iter().all(
            |k| matches!(k.state(), BodyState::Star(s) if s.interior.is_some() == state.interior.is_some())
        ));
    }
}

/// A planet at another date (#1526, `system::planet_at`), on the
/// earth-like reference. At the present, every planet is its present
/// keyframe, value for value (`regression::canonical`: without node
/// ids): a regression net on the code's own output. At an earlier date, halfway from the ZAMS
/// (`science::stellar::life`) to the present, the closest planet has that
/// age and receives the present's flux times the ratio of the star's
/// luminosities at the two dates (`science::stellar::main_sequence`): on
/// a kept orbit the flux is proportional to the luminosity. At that date
/// the rotation of every planet that keeps an envelope (its chain stops
/// at the envelope: no climate) is braked up to that date, not to the
/// present: it cites one star age. The star, a moon (#1527) and a planet
/// the draw did not place are refused.
fn a_planet_at_a_date() {
    let r = &references()[EARTH_LIKE_REFERENCE];
    let present = *r.drawn.age.value();
    let json =
        |state: &BodyState| canonical(&serde_json::to_value(state).expect("a state serialises"));
    for (placement, timeline) in r.drawn.placements.iter().zip(&r.timelines[1..]) {
        let body = placement.designation;
        let again = planet_at(&r.drawn, &r.trace, body, present)
            .unwrap_or_else(|error| panic!("a_planet_at_a_date: {body} at the present: {error}"));
        let (_, shared) = timeline.present_keyframe().expect("a present keyframe");
        let difference = first_difference(&json(again.state()), &json(shared.state()));
        assert!(
            difference.is_none(),
            "a_planet_at_a_date: {body} at the present: {difference:?}"
        );
    }
    let star = &r.drawn.star;
    let (mass, metallicity) = (*star.mass.value(), *star.metallicity.value());
    let zams = life(mass, metallicity).unwrap().zams;
    let date = Gyr((zams.0 + present.0) / 2.0);
    let luminosity = main_sequence(mass, metallicity, date).unwrap().luminosity;
    let closest = &r.drawn.placements[0];
    let body = closest.designation;
    let then = planet_at(&r.drawn, &r.trace, body, date)
        .unwrap_or_else(|error| panic!("a_planet_at_a_date: {body} at {} Gyr: {error}", date.0));
    let BodyState::Planet(then) = then.state() else {
        panic!("a_planet_at_a_date: {body} is not a planet");
    };
    assert_eq!(then.age.value().0, date.0, "a_planet_at_a_date: {body}");
    // It is the asked earth-like: its day is Earth's at every date (#1533).
    let day = closest
        .trial
        .archetype
        .as_ref()
        .and_then(archetype_placement)
        .and_then(|placed| placed.rotation?.day());
    assert_eq!(
        Some(*then.spin.rotation_period.value()),
        day,
        "a_planet_at_a_date: {body}"
    );
    let flux = |sources: &timeline::StellarSources| sources.primary().flux.value().0;
    let got = flux(&then.sources) / flux(&closest.trial.sources);
    let expected = luminosity.0 / star.luminosity.value().0;
    assert!(
        (got / expected - 1.0).abs() < FLUX_RATIO_TOLERANCE,
        "a_planet_at_a_date: {body} flux ratio {got} vs luminosity ratio {expected}"
    );
    let ages_cited = |graph: &CauseGraph, id: NodeId| {
        let (mut pending, mut seen, mut ages) = (vec![id], BTreeSet::new(), 0);
        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            let node = graph.node(id).unwrap();
            ages += usize::from(node.code.as_str() == "system.star.age");
            if let Origin::Derived { from } = &node.origin {
                pending.extend(from);
            }
        }
        ages
    };
    let mut enveloped = 0;
    for (placement, (present_state, _)) in r.drawn.placements.iter().zip(r.planets()) {
        if present_state.surface.is_some() {
            continue;
        }
        let body = placement.designation;
        let keyframe = planet_at(&r.drawn, &r.trace, body, date).unwrap_or_else(|error| {
            panic!("a_planet_at_a_date: {body} at {} Gyr: {error}", date.0)
        });
        let BodyState::Planet(state) = keyframe.state() else {
            panic!("a_planet_at_a_date: {body} is not a planet");
        };
        let ages = ages_cited(keyframe.causes(), state.spin.rotation_period.node());
        assert_eq!(
            ages, 1,
            "a_planet_at_a_date: {body} spin cites {ages} star ages"
        );
        if let (Some(then), Some(now)) = (&state.wind_profile, &present_state.wind_profile) {
            assert_eq!(
                then.value(),
                now.value(),
                "a_planet_at_a_date: {body} winds"
            );
        }
        enveloped += 1;
    }
    assert!(enveloped > 0, "a_planet_at_a_date: no enveloped planet");
    let system = r.drawn.designation.system;
    let unplaced = u32::try_from(r.drawn.placements.len()).unwrap();
    for body in [
        r.drawn.designation,
        Designation::moon(system, 0, 1).unwrap(),
        Designation::planet(system, unplaced).unwrap(),
    ] {
        assert!(
            matches!(
                planet_at(&r.drawn, &r.trace, body, present),
                Err(SystemError::NotAPlanet { .. })
            ),
            "a_planet_at_a_date: {body} is not refused"
        );
    }
}

/// Definition: the longest value, in characters of compact JSON, that a
/// difference message prints.
const DIFFERENCE_VALUE_CHARS: usize = 80;

/// Where two lists of timelines first differ: both counts, or the first
/// unequal timeline's body with the first differing field.
fn timelines_difference(again: &[Timeline], shared: &[Timeline]) -> Option<String> {
    if again.len() != shared.len() {
        return Some(format!("{} timelines vs {}", again.len(), shared.len()));
    }
    let (a, b) = again.iter().zip(shared).find(|(a, b)| a != b)?;
    let field = first_difference(
        &serde_json::to_value(a).expect("a timeline serialises"),
        &serde_json::to_value(b).expect("a timeline serialises"),
    )
    .unwrap_or_else(|| "unequal but serialised the same (a NaN?)".to_owned());
    Some(format!("{}: {field}", b.body))
}

/// Definition: the characters a difference message keeps before the first
/// character where two long values differ, when it skips their common start.
const DIFFERENCE_CONTEXT_CHARS: usize = 20;

/// The first JSON pointer (RFC 6901, the root written `(root)`) where two
/// values differ, with both values cut to `DIFFERENCE_VALUE_CHARS`: object
/// keys in sorted order, a missing key shown as `absent`, arrays by index
/// then by length. Two values that differ late are shown from
/// `DIFFERENCE_CONTEXT_CHARS` before their first differing character.
fn first_difference(a: &Value, b: &Value) -> Option<String> {
    fn leaves(a: Option<&Value>, b: Option<&Value>) -> (String, String) {
        let text = |value: Option<&Value>| value.map_or("absent".to_owned(), Value::to_string);
        let (a, b) = (text(a), text(b));
        let common = a.chars().zip(b.chars()).take_while(|(a, b)| a == b).count();
        let skip = if common + DIFFERENCE_CONTEXT_CHARS >= DIFFERENCE_VALUE_CHARS {
            common - DIFFERENCE_CONTEXT_CHARS
        } else {
            0
        };
        let cut = |text: String| {
            let mut shown: String = if skip > 0 {
                "…".to_owned()
            } else {
                String::new()
            };
            shown.extend(text.chars().skip(skip).take(DIFFERENCE_VALUE_CHARS));
            if text.chars().count() > skip + DIFFERENCE_VALUE_CHARS {
                shown.push('…');
            }
            shown
        };
        (cut(a), cut(b))
    }
    fn at(pointer: &str) -> &str {
        if pointer.is_empty() {
            "(root)"
        } else {
            pointer
        }
    }
    fn walk(pointer: String, a: Option<&Value>, b: Option<&Value>) -> Option<String> {
        match (a, b) {
            (Some(Value::Object(a)), Some(Value::Object(b))) => {
                let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
                keys.into_iter().find_map(|key| {
                    let segment = key.replace('~', "~0").replace('/', "~1");
                    walk(format!("{pointer}/{segment}"), a.get(key), b.get(key))
                })
            }
            (Some(Value::Array(a)), Some(Value::Array(b))) => a
                .iter()
                .zip(b)
                .enumerate()
                .find_map(|(i, (a, b))| walk(format!("{pointer}/{i}"), Some(a), Some(b)))
                .or_else(|| {
                    (a.len() != b.len())
                        .then(|| format!("{}: length {} vs {}", at(&pointer), a.len(), b.len()))
                }),
            (a, b) if a == b => None,
            (a, b) => {
                let (a, b) = leaves(a, b);
                Some(format!("{}: {a} vs {b}", at(&pointer)))
            }
        }
    }
    walk(String::new(), Some(a), Some(b))
}

/// `generate`'s contract with its readers (`adapters::run_world`): one timeline per
/// body, the star first then the placements in order, then the moons, each with its body
/// seed and one keyframe at the present; the draw's ids index the trace.
fn the_timelines_follow_the_draw() {
    for r in references() {
        let who = r.drawn.designation.to_string();
        let present = *r.drawn.age.value();
        assert_eq!(
            r.timelines.len(),
            1 + r.drawn.placements.len() + r.drawn.moons.len(),
            "{who}"
        );
        let star = &r.timelines[0];
        assert_eq!(star.body, r.drawn.designation, "{who}");
        assert_eq!(star.seed, r.drawn.seed, "{who}");
        assert!(
            matches!(
                star.present_keyframe().unwrap().1.state(),
                BodyState::Star(_)
            ),
            "{who}: the first timeline is not the star's"
        );
        for (i, p) in r.drawn.placements.iter().chain(&r.drawn.moons).enumerate() {
            let timeline = &r.timelines[i + 1];
            assert_eq!(timeline.body, p.designation, "{who}");
            assert_eq!(timeline.seed, p.seed, "{}", p.designation);
            assert!(
                r.trace.node(p.trial.mass.node()).is_some(),
                "{}: the trial mass is not in the trace",
                p.designation
            );
        }
        for timeline in &r.timelines {
            let body = timeline.body.to_string();
            assert_eq!(timeline.engine, ENGINE_VERSION, "{body}");
            assert_eq!(timeline.present, present, "{body}");
            assert!(timeline.present_keyframe().is_some(), "{body}");
            for keyframe in &timeline.keyframes {
                keyframe.validate().unwrap();
            }
        }
        for timeline in &r.timelines[1..] {
            assert_eq!(timeline.keyframes.len(), 1, "{}", timeline.body);
        }
    }
}

fn every_reference_planet_is_modelled() {
    let mut count = 0;
    for r in references() {
        assert_eq!(
            r.planets().count(),
            r.drawn.placements.len(),
            "{}",
            r.drawn.designation
        );
        for (state, _) in r.planets() {
            state.validate().unwrap();
            count += 1;
        }
    }
    assert!(count > 0);
}

/// Every moon of the references validates, orbits its planet, reads its
/// planet's year, is synchronous with obliquity 0 against its orbit
/// (#1296), resonant on an eccentric captured orbit (#1297) or still
/// free, most of them locked, and lies outside its
/// planet's rigid Roche limit `R_p (2 ρ_p / ρ_m)^⅓` (Roche 1849, the
/// rigid-body form). A giant's moons need no floor under the first
/// orbit's 4 radii as the density ratio stays under 32; a rocky planet's
/// impact moon (#1297) is born at 1.3 fluid Roche limits of a 3300 kg/m³
/// moon, beyond it.
fn every_moon_is_a_moon_of_its_planet() {
    let (mut count, mut synchronous) = (0, 0);
    for r in references() {
        let planets: Vec<&PlanetState> = r.planets().map(|(state, _)| state).collect();
        for (moon, (state, _)) in r.drawn.moons.iter().zip(r.moons()) {
            let who = moon.designation.to_string();
            state.validate().unwrap();
            let BodyPath::Moon { planet: rank, .. } = moon.designation.body else {
                panic!("{who}: not a moon");
            };
            assert_eq!(state.orbit.host, BodyPath::Planet { rank }, "{who}");
            let planet = planets[rank as usize];
            assert_eq!(state.year.value(), planet.orbit.period.value(), "{who}");
            // The planet's tides lock a moon within the age (Barnes 2017's
            // integration), or leave it free: a far moon of a young
            // system (seed 1's `c V`, 58 radii out at 98 Myr) still turns.
            match state.spin.state.value() {
                SpinState::Synchronous { .. } => {
                    assert_eq!(state.spin.obliquity.value().0, 0.0, "{who}");
                    synchronous += 1;
                }
                SpinState::Free => {}
                // A captured moon's eccentric orbit (e from 0.1, #1297)
                // traps it in a spin-orbit resonance, as Mercury's.
                SpinState::Resonant { .. } if state.orbit.eccentricity.value().get() >= 0.1 => {}
                other => panic!("{who}: {other:?}"),
            }
            let density = |s: &PlanetState| s.bulk.mean_density.value().0;
            let ratio = density(planet) / density(state);
            assert!(ratio < 32.0, "{who}: density ratio {ratio}");
            let radius = Metre::from(*planet.bulk.radius.value()).0;
            let roche = radius * (2.0 * ratio).cbrt();
            let a = Metre::from(*state.orbit.semi_major_axis.value()).0;
            assert!(a > roche, "{who}: {a} m inside the Roche limit {roche} m");
            count += 1;
        }
    }
    assert!(count > 0, "the references have moons");
    assert!(
        2 * synchronous > count,
        "{synchronous} of {count} moons locked"
    );
}

/// An enveloped planet that is no gas giant publishes the winds it blows
/// without its star (#1605); a gas giant and a body with a surface do not.
fn ice_giants_and_mini_neptunes_have_a_wind_profile() {
    let mut count = 0;
    for r in references() {
        for (state, _) in r.planets().chain(r.moons()) {
            let enveloped = matches!(
                state.class.value(),
                PlanetClass::IceGiant | PlanetClass::HotNeptune | PlanetClass::MiniNeptune
            );
            assert_eq!(state.wind_profile.is_some(), enveloped, "{:?}", state.class);
            count += usize::from(enveloped);
        }
    }
    assert!(count > 0, "the references have ice giants or mini-Neptunes");
}

/// A gas giant publishes what its storms follow from (#1606); no other body
/// does.
fn gas_giants_have_storms() {
    let mut count = 0;
    for r in references() {
        for (state, _) in r.planets().chain(r.moons()) {
            let giant = matches!(
                state.class.value(),
                PlanetClass::GasGiant | PlanetClass::HotJupiter
            );
            assert_eq!(state.storms.is_some(), giant, "{:?}", state.class);
            count += usize::from(giant);
        }
    }
    assert!(count > 0, "the references have gas giants");
    // At another date they follow from the same start of their cycle.
    let r = &references()[0];
    let (body, now) = (r.drawn.placements.iter().zip(r.planets()))
        .find_map(|(p, (state, _))| Some((p.designation, state.storms.clone()?)))
        .expect("reference 1 has a gas giant");
    let date = Gyr(r.drawn.age.value().0 / 2.0);
    let keyframe = planet_at(&r.drawn, &r.trace, body, date).expect("a dated gas giant");
    let BodyState::Planet(state) = keyframe.state() else {
        panic!("{body} is not a planet");
    };
    let then = state.storms.as_ref().expect("a gas giant's storms");
    assert_eq!(then.profile.value(), now.profile.value());
    assert_eq!(then.hemisphere.value(), now.hemisphere.value());
    assert_eq!(then.epoch.value(), now.epoch.value());
}

/// Every giant's chain keeps the bounds the Solar System's moons gave
/// (#1296): 2 to 5 moons, the first at 4 to 8 giant radii, neighbours in
/// 2:1 or at least 10 mutual Hill radii apart, and the disc's mass conserved within its drawn range (1 to
/// 2.5e-4 of a gas giant, 0.9 to 1.2e-4 of an ice giant).
fn the_giants_chains_keep_the_solar_system_bounds() {
    let mut gas_chains = 0;
    for r in references() {
        for (rank, (placement, (giant, _))) in
            r.drawn.placements.iter().zip(r.planets()).enumerate()
        {
            let moons: Vec<&Placement> = r
                .drawn
                .moons
                .iter()
                .filter(|m| matches!(m.designation.body, BodyPath::Moon { planet, .. } if planet as usize == rank))
                .collect();
            let who = name(r, placement);
            // Numbered 1..n without gaps (a Roche drop leaves none),
            // closest first.
            for (k, moon) in moons.iter().enumerate() {
                assert!(
                    matches!(moon.designation.body, BodyPath::Moon { index, .. } if index as usize == k + 1),
                    "{who}: moon numbers"
                );
            }
            for two in moons.windows(2) {
                assert!(
                    two[0].trial.orbit.semi_major_axis.value().0
                        < two[1].trial.orbit.semi_major_axis.value().0,
                    "{who}: axes increase"
                );
            }
            if moons.is_empty() {
                continue;
            }
            let class = *giant.class.value();
            let gas = matches!(class, PlanetClass::GasGiant | PlanetClass::HotJupiter);
            // A rocky planet's moons (impact, debris, captured) are checked
            // by the system crate's tests (#1297).
            if !gas && !matches!(class, PlanetClass::IceGiant | PlanetClass::HotNeptune) {
                continue;
            }
            gas_chains += usize::from(gas);
            // A Triton-like capture (#1316) is the moon whose orbit is not
            // inclined by the giant's obliquity alone: at most one, of an
            // ice giant, numbered last.
            let obliquity = giant.spin.obliquity.value().0;
            let captured: Vec<&&Placement> = moons
                .iter()
                .filter(|m| m.trial.orbit.inclination.value().0 != obliquity)
                .collect();
            assert!(captured.len() <= 1, "{who}: {} captures", captured.len());
            let capture = captured.first().copied().copied();
            if let Some(capture) = capture {
                assert_eq!(class, PlanetClass::IceGiant, "{who}: capture");
                assert!(
                    std::ptr::eq(*moons.last().unwrap(), capture),
                    "{who}: capture last"
                );
                let ratio = capture.trial.mass.value().0 / giant.bulk.mass.value().0;
                assert!((1.5e-4..=3.0e-4).contains(&ratio), "{who}: ratio {ratio}");
                let radius = AstronomicalUnit::from(Metre::from(*giant.bulk.radius.value())).0;
                let radii = capture.trial.orbit.semi_major_axis.value().0 / radius;
                assert!((12.0..=16.0).contains(&radii), "{who}: {radii} radii");
                assert_eq!(capture.trial.orbit.eccentricity.value().get(), 0.0, "{who}");
                assert_eq!(capture.trial.ice_line.value().0, 0.0, "{who}");
                let i = capture.trial.orbit.inclination.value().0;
                assert!((0.0..=180.0).contains(&i), "{who}: i {i}");
            }
            // The regular chain: the capture is not counted below.
            let regular_moons: Vec<&Placement> = moons
                .iter()
                .copied()
                .filter(|m| capture.is_none_or(|c| !std::ptr::eq(*m, c)))
                .collect();
            let moons = regular_moons;
            // 2 to 5 drawn, fewer when the reach cuts the chain; a capture
            // can leave none.
            let fewest = usize::from(capture.is_none());
            assert!(
                (fewest..=5).contains(&moons.len()),
                "{who}: {}",
                moons.len()
            );
            // Barnes & O'Brien's bound: every moon kept lies below it, and
            // the chain is whole when no moon of the disc could exceed it.
            let bound = EarthMass::from(tides::max_moon_mass(
                Kilogram::from(*placement.trial.host_mass.value()),
                Kilogram::from(*giant.bulk.mass.value()),
                Metre::from(*giant.bulk.radius.value()),
                Metre::from(*placement.trial.orbit.semi_major_axis.value()),
                ENVELOPED_K2_OVER_Q,
                Second::from(Year::from(*r.drawn.age.value())),
            ))
            .0;
            for moon in &moons {
                assert!(moon.trial.mass.value().0 <= bound, "{who}: above eq 8");
            }
            let whole = bound >= 2.5e-4 * giant.bulk.mass.value().0;
            if !whole {
                continue;
            }
            let radius = AstronomicalUnit::from(Metre::from(*giant.bulk.radius.value())).0;
            if moons.is_empty() {
                continue;
            }
            let first = moons[0].trial.orbit.semi_major_axis.value().0 / radius;
            let band = if capture.is_some() {
                2.0..=4.0
            } else {
                4.0..=8.0
            };
            assert!(band.contains(&first), "{who}: first orbit {first} radii");
            let host = SolarMass::from(Kilogram::from(*giant.bulk.mass.value()));
            let pair = |m: &Placement| Pair {
                mass: *m.trial.mass.value(),
                a: *m.trial.orbit.semi_major_axis.value(),
                e: *m.trial.orbit.eccentricity.value(),
            };
            for two in moons.windows(2) {
                let ratio =
                    two[1].trial.orbit.period.value().0 / two[0].trial.orbit.period.value().0;
                let delta = mutual_hill_spacing(pair(two[0]), pair(two[1]), host);
                assert!(
                    (ratio - 2.0).abs() < 1e-9 || (10.0 - 1e-9..=28.0 + 1e-9).contains(&delta),
                    "{who}: ratio {ratio}, spacing {delta}"
                );
            }
            let total: f64 = moons.iter().map(|m| m.trial.mass.value().0).sum();
            let share = total / giant.bulk.mass.value().0;
            let (lo, hi) = if gas {
                (1.0e-4, 2.5e-4)
            } else {
                (0.9e-4, 1.2e-4)
            };
            let kept = if capture.is_some() { 1.0 / 200.0 } else { 1.0 };
            let (lo, hi) = (lo * kept, hi * kept);
            assert!(
                (lo * (1.0 - 1e-12)..=hi * (1.0 + 1e-12)).contains(&share),
                "{who}: disc {share}"
            );
        }
    }
    assert!(gas_chains > 0, "a reference gas giant has moons");
}

fn every_trial_seed_is_unique() {
    for r in references() {
        let seeds: BTreeSet<u64> = r
            .drawn
            .placements
            .iter()
            .map(|p| p.trial.seed.get())
            .collect();
        assert_eq!(
            seeds.len(),
            r.drawn.placements.len(),
            "trial seeds repeat in {}",
            r.drawn.designation
        );
    }
}

fn the_earth_like_reference_has_a_surface() {
    // The archetype's promise (a definition, not a pin): an asked
    // earth-like is a planet with a surface, whatever its envelope draw
    // would have given (#695). Finding it also checks that the asked
    // archetype is placed. Folded into the shared build (ruling of
    // 2026-11-25: its own draw alone took 138 s of tier 2).
    let earth_like = ArchetypeId(Code::of("earth-like"));
    let r = &references()[EARTH_LIKE_REFERENCE];
    let (placement, state) = r
        .drawn
        .placements
        .iter()
        .zip(r.planets().map(|(state, _)| state))
        .find(|(p, _)| p.trial.archetype.as_ref() == Some(&earth_like))
        .expect("reference 7 asks an earth-like");
    assert!(
        state.surface.is_some(),
        "{} {:?}",
        placement.designation,
        state.class
    );
    assert_eq!(state.envelope_fraction.value().get(), 0.0);
    // Study 74 (#1079): its N2 reaches Earth's within 1 %, its CO2,
    // which the carbonate thermostat sets whatever the inventory (#1168),
    // is recorded unreachable.
    let outcomes: Vec<_> = state.targets.iter().map(|t| *t.value()).collect();
    assert_eq!(
        outcomes,
        [TargetOutcome::Reached, TargetOutcome::Unreachable],
        "{}",
        placement.designation
    );
}

/// An asked earth-like reaches both paths (moved from the system crate's
/// tier 1, where its climate part took 5.6 s since the outer RCE loop,
/// #852): the state holds the archetype's composition and obliquity as
/// input leaves of its keyframe's graph, and `classify`'s read of the
/// trial agrees with the state on the class and has an obliquity.
fn the_asked_earth_like_reaches_both_paths() {
    let earth_like = ArchetypeId(Code::of("earth-like"));
    let composition = archetype_composition(&earth_like).expect("earth-like asks a composition");
    let asked_obliquity = archetype_placement(&earth_like)
        .and_then(|p| p.obliquity)
        .expect("earth-like asks an obliquity");
    let (r, placement, state, graph) = planets()
        .find(|(.., placement, _, _)| placement.trial.archetype.as_ref() == Some(&earth_like))
        .map(|(_, r, placement, state, graph)| (r, placement, state, graph))
        .expect("reference 7 asks an earth-like");
    let input = |id: NodeId| graph.node(id).unwrap().origin == Origin::Leaf(Provenance::Input);
    for (leaf, asked) in [
        (
            state.composition.core_mass_fraction,
            composition.core_mass_fraction,
        ),
        (
            state.composition.water_fraction,
            composition.water_fraction.map(|w| w.0),
        ),
        (state.envelope_fraction, composition.envelope_fraction),
    ] {
        assert_eq!(Some(leaf.value().get()), asked);
        assert!(input(leaf.node()), "{leaf:?}");
    }
    assert_eq!(state.spin.obliquity.value().0, asked_obliquity.0);
    assert!(input(state.spin.obliquity.node()));
    let reads = reads_of(r, placement);
    assert!(!reads.is_empty());
    for read in reads {
        assert_eq!(read.read.outcome.class, *state.class.value());
        assert!(read.read.obliquity.is_some());
    }
}

fn the_obliquity_classify_reads_is_the_placements() {
    // mapgen3's condition (B2): a body with a surface has a class without
    // the giant law, and the obliquity `classify`'s read of its trial is the
    // placement's, bit for bit (it does not depend on the radius); a
    // giant's reads have none.
    let mut checked = 0;
    for (_, r, placement, state, _) in planets() {
        let reads = reads_of(r, placement);
        assert!(
            !reads.is_empty(),
            "{}: no read of its trial",
            name(r, placement)
        );
        if state.surface.is_some() {
            assert!(!is_giant(*state.class.value()), "{}", name(r, placement));
            for read in reads {
                let obliquity = read.read.obliquity.unwrap_or_else(|| {
                    panic!(
                        "{}: a body with a surface read no obliquity",
                        name(r, placement)
                    )
                });
                assert_eq!(
                    obliquity.0.to_bits(),
                    placement.spin.obliquity.value().0.to_bits(),
                    "{}",
                    name(r, placement)
                );
                checked += 1;
            }
        } else if is_giant(*state.class.value()) {
            for read in reads {
                assert!(read.read.obliquity.is_none(), "{}", name(r, placement));
            }
        }
    }
    assert!(checked > 0);
}

/// The draw classifies the eccentric trial it keeps (#771, K1): each
/// placement's class, in the draw's trace, is cited by exactly one
/// `system.draw.class` node, its single source, of the timeline state's
/// value. Read from the trace, not from the classifier's log, so it fails
/// if the model ran the chain again instead of reusing the draw's (#791).
/// The timeline's states hold ids of their own graph, so the class node
/// is taken from `model` on a clone of the draw's trace: it returns the
/// adopted chain's class node, which the draw's node must cite.
fn the_draw_class_is_the_state_class() {
    for (_, r, placement, state, _) in planets() {
        let class = model(placement, &mut r.trace.clone()).unwrap().class.node();
        let citing: Vec<_> = (0..r.trace.len())
            .filter_map(|i| r.trace.node(node_id(i)))
            .filter(|node| node.code == Code::of("system.draw.class"))
            .filter(|node| matches!(&node.origin, Origin::Derived { from } if from[..] == [class]))
            .collect();
        assert_eq!(citing.len(), 1, "{}", name(r, placement));
        assert_eq!(
            citing[0].value,
            state.class.value().node_value(),
            "{}",
            name(r, placement)
        );
    }
}

/// Every reference placement carries the chain the draw ran (#771), so
/// the model does not run it again.
fn every_reference_placement_carries_its_chain() {
    for (_, r, placement, _, _) in planets() {
        assert!(placement.chain.is_some(), "{}", name(r, placement));
    }
}

/// The draw's class node of a kept try cites the chain's class node
/// alone, of the same value (one class node per planet, #771).
fn the_draw_class_cites_the_chain_class() {
    let mut checked = 0;
    for r in references() {
        for node in (0..r.trace.len()).filter_map(|i| r.trace.node(node_id(i))) {
            if node.code != Code::of("system.draw.class") {
                continue;
            }
            let Origin::Derived { from } = &node.origin else {
                panic!("{}: a class leaf", r.drawn.designation);
            };
            assert_eq!(from.len(), 1, "{}: {from:?}", r.drawn.designation);
            let source = r.trace.node(from[0]).unwrap();
            assert_eq!(source.code, Code::of("planet.class"));
            assert_eq!(source.value, node.value);
            checked += 1;
        }
    }
    assert!(checked > 0);
}

/// A planet with a surface has one obliquity node: its spin's is the one
/// its chain's climate read.
fn one_obliquity_node_per_surface_planet() {
    for (_, r, placement, state, _) in planets() {
        let chain = placement.chain.as_ref().unwrap();
        match chain.obliquity() {
            Some(obliquity) => {
                assert!(state.surface.is_some(), "{}", name(r, placement));
                assert_eq!(
                    obliquity.node(),
                    placement.spin.obliquity.node(),
                    "{}",
                    name(r, placement)
                );
            }
            None => assert!(state.surface.is_none(), "{}", name(r, placement)),
        }
    }
}

/// The rotation period is drawn once per planet: the chain of a planet
/// with a surface records it with its obliquity, and the draw reuses the
/// node (a planet without a surface, or a giant, gets its own from the
/// draw). The trace holds one `system.draw.rotation-period` node per
/// placement and per moon, and each placement's period is what the tides
/// left of one of them (`system.tide.rotation-period`, #604), derived from
/// the planet's own mass. A rocky planet with an impact moon (#1297)
/// starts instead from the moon's period
/// (`system.moons.impact-rotation-period`, its post-impact spin drawn on
/// the planet's mass), kept as is when corotating, else braked by the
/// star's tides. An archetype's own day (#1533) is that one node, an input.
fn the_chain_draws_the_rotation_once() {
    for (_, r, _, _, _) in planets().filter(|(.., state, _)| state.surface.is_some()) {
        let periods: Vec<NodeId> = (0..r.trace.len())
            .map(node_id)
            .filter(|id| r.trace.node(*id).unwrap().code.as_str() == "system.draw.rotation-period")
            .collect();
        assert_eq!(
            periods.len(),
            r.drawn.placements.len() + r.drawn.moons.len(),
            "{:?}",
            r.inputs.seed
        );
        let sources = |node: NodeId| match &r.trace.node(node).unwrap().origin {
            Origin::Derived { from } => from.clone(),
            Origin::Leaf(_) => Vec::new(),
            _ => unreachable!("an origin added later"),
        };
        let mut seen = Vec::new();
        for placement in r.drawn.placements.iter().chain(&r.drawn.moons) {
            let node = placement.spin.rotation_period.node();
            let code = |id: NodeId| r.trace.node(id).unwrap().code.as_str();
            let impact = |id: NodeId| code(id) == "system.moons.impact-rotation-period";
            // A rocky planet with an impact moon takes its period from the
            // moon's, not from the drawn primordial one (#1297): the drawn
            // node stays in the trace, unused.
            let moon = if impact(node) {
                Some(node)
            } else {
                sources(node).into_iter().find(|&id| impact(id))
            };
            if let Some(moon) = moon {
                let from = sources(moon);
                // The formed planet's mass, derived from the trial's.
                let mut ancestors = from.clone();
                let mut i = 0;
                while i < ancestors.len() {
                    ancestors.extend(sources(ancestors[i]));
                    i += 1;
                }
                assert!(
                    ancestors.contains(&placement.trial.mass.node()),
                    "{}",
                    name(r, placement)
                );
                assert!(
                    !from
                        .iter()
                        .any(|&id| periods.contains(&id)
                            || code(id) == "system.tide.rotation-period"),
                    "{}",
                    name(r, placement)
                );
                continue;
            }
            // An archetype's own day is an input, published as asked while
            // the star leaves the planet free (#1533).
            let asked = placement
                .trial
                .archetype
                .as_ref()
                .and_then(archetype_placement)
                .and_then(|placed| placed.rotation?.day());
            if let Some(day) = asked {
                // A locked one takes the star's period, from break-up.
                if *placement.spin.state.value() != SpinState::Free {
                    continue;
                }
                assert_eq!(
                    *placement.spin.rotation_period.value(),
                    day,
                    "{}",
                    name(r, placement)
                );
                assert_eq!(
                    r.trace.node(node).unwrap().origin,
                    Origin::Leaf(Provenance::Input),
                    "{}",
                    name(r, placement)
                );
                continue;
            }
            let code = code(node);
            assert_eq!(
                code,
                "system.tide.rotation-period",
                "{}",
                name(r, placement)
            );
            let drawn: Vec<NodeId> = sources(node)
                .into_iter()
                .filter(|id| periods.contains(id))
                .collect();
            let [primordial] = drawn.as_slice() else {
                panic!("{}: {drawn:?}", name(r, placement));
            };
            // Two placements never share a primordial period.
            assert!(!seen.contains(primordial), "{}", name(r, placement));
            seen.push(*primordial);
            assert!(
                sources(*primordial).contains(&placement.trial.mass.node()),
                "{}",
                name(r, placement)
            );
        }
    }
}

/// The id of the `i`-th node of a trace.
fn node_id(i: usize) -> NodeId {
    serde_json::from_value(serde_json::json!(i)).unwrap()
}

/// Pin (first run, 2026-11-27, macOS; a regression net, not a source):
/// designation, class, liquid, biosphere, surface temperature in K. The
/// temperature is within `TEMPERATURE_TOLERANCE_K`; the rest is exact.
/// The runaway-greenhouse and steam-world rows (up to 3702 K) are pinned
/// as the model gives them with the infrared column open past 5000 cm⁻¹
/// (#783, #781), then re-pinned for engine 8 (#828): their airs, 3 to
/// 1200 bar of CO₂, take CO₂'s heat capacity at the column's temperature
/// (60 to 63 J mol⁻¹ K⁻¹ from 1850 to 3700 K, against 37.13 before),
/// whose flatter adiabat cools them by 120 to 675 K under study 41's
/// predictions, which held it at 298.15 K. Re-pinned for system engine
/// 27 (#955, the user's approval of 2026-12-06): the shortwave table
/// reaches 0.6 µm on 9 g-points, so water's visible lines close the
/// steam's window (Wiki study 41, correction of 2026-12-06), and the
/// seven runaway and steam rows move by −86 to +134 K; no other row
/// moves past the tolerance.
/// Re-pinned for system engine 50 (#1108, the user's approval of
/// 2026-12-08): a planet of 20 to 30 M⊕ is an ice giant, so 84266 c@5 and
/// 20230 c@7 are ice giants and 65909 c@8 a hot Neptune instead of a
/// lava world (Wiki study 64).
const PLANETS: &[(&str, &str, &str, &str, Option<f64>)] = &[
    ("MGS 17371 b@1", "hot-jupiter", "none", "none", None),
    ("MGS 17371 c@1", "gas-giant", "none", "none", None),
    ("MGS 19340 b@2", "hot-jupiter", "none", "none", None),
    ("MGS 19340 c@2", "gas-giant", "none", "none", None),
    ("MGS 39555 b@3", "gas-giant", "none", "none", None),
    ("MGS 39555 c@3", "gas-giant", "none", "none", None),
    ("MGS 23899 b@4", "hot-jupiter", "none", "none", None),
    ("MGS 84266 b@5", "rocky", "none", "lifeless", Some(821.6)),
    ("MGS 84266 c@5", "ice-giant", "none", "none", None),
    ("MGS 84266 d@5", "gas-giant", "none", "none", None),
    (
        "MGS 43177 b@6",
        "runaway-greenhouse",
        "none",
        "lifeless",
        Some(3412.0),
    ),
    (
        "MGS 43177 c@6",
        "runaway-greenhouse",
        "none",
        "lifeless",
        Some(3616.0),
    ),
    (
        "MGS 43177 d@6",
        "runaway-greenhouse",
        "none",
        "lifeless",
        Some(2634.8),
    ),
    (
        "MGS 43177 e@6",
        "runaway-greenhouse",
        "none",
        "lifeless",
        Some(2109.8),
    ),
    (
        "MGS 43177 f@6",
        "runaway-greenhouse",
        "none",
        "lifeless",
        Some(1881.8),
    ),
    ("MGS 20230 b@7", "rocky", "water", "lifeless", Some(288.0)),
    ("MGS 20230 c@7", "ice-giant", "none", "none", None),
    ("MGS 65909 b@8", "hot-neptune", "none", "none", None),
    ("MGS 65909 c@8", "hot-neptune", "none", "none", None),
    (
        "MGS 65909 d@8",
        "runaway-greenhouse",
        "none",
        "lifeless",
        Some(1470.0),
    ),
    (
        "MGS 65909 e@8",
        "runaway-greenhouse",
        "none",
        "lifeless",
        Some(1189.7),
    ),
    ("MGS 65909 f@8", "gas-giant", "none", "none", None),
];

fn row(state: &PlanetState, designation: String) -> (String, String, String, String, Option<f64>) {
    let surface = state.surface.as_ref();
    (
        designation,
        state.class.value().code().to_owned(),
        surface
            .and_then(|s| s.liquid.as_ref())
            .map_or("none", |l| l.kind.value().code())
            .to_owned(),
        surface.map_or("none", |s| s.life.value().code()).to_owned(),
        surface.map(|s| s.climate.surface_temperature.value().0),
    )
}

fn the_reference_planets_are_pinned() {
    let actual: Vec<_> = planets()
        .map(|(_, r, p, state, _)| {
            row(
                state,
                p.designation.to_string() + &format!("@{}", r.inputs.seed.get()),
            )
        })
        .collect();
    let printed = actual
        .iter()
        .map(|(d, c, l, b, t)| format!("({d:?}, {c:?}, {l:?}, {b:?}, {t:.1?}),"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(actual.len(), PLANETS.len(), "pinned table:\n{printed}");
    for (got, want) in actual.iter().zip(PLANETS) {
        assert_eq!(
            (
                got.0.as_str(),
                got.1.as_str(),
                got.2.as_str(),
                got.3.as_str()
            ),
            (want.0, want.1, want.2, want.3),
            "pinned table:\n{printed}"
        );
        match (got.4, want.4) {
            (Some(g), Some(w)) => assert!(
                (g - w).abs() <= TEMPERATURE_TOLERANCE_K,
                "{}: {g} K against {w} K\npinned table:\n{printed}",
                got.0
            ),
            (None, None) => {}
            other => panic!("{}: temperature {other:?}\n{printed}", got.0),
        }
    }
}

/// Pin (first run, 2026-11-27, macOS): how many reference planets have a
/// biosphere (none: the one earth-like planet drew `lifeless`), and how
/// many of them have no liquid water in their second climate. The check
/// is vacuous until a reference has a living planet.
const LIVING: usize = 0;
const LIVING_WITHOUT_WATER_AFTER_OXYGEN: usize = 0;

fn living_planets_keep_their_stage() {
    // Review Focus 1, S8: life needs liquid water in the first climate (the
    // life node's first parent is its liquid). The second climate, solved
    // on the oxygenated air, may lose it; the stage stays, and the number
    // that lost it is pinned.
    let mut living = 0;
    let mut lost = 0;
    for (_, r, placement, state, graph) in planets() {
        let Some(surface) = state.surface.as_ref() else {
            continue;
        };
        let life = *surface.life.value();
        if life == Biosphere::Lifeless {
            continue;
        }
        living += 1;
        let node = graph.node(surface.life.node()).unwrap();
        let Origin::Derived { from } = &node.origin else {
            panic!("{}: the life node is a leaf", name(r, placement));
        };
        let first = graph.node(from[0]).unwrap();
        assert_eq!(
            first.value,
            timeline::NodeValue::Code(Code::of(LiquidKind::Water.code())),
            "{}: life without liquid water in the first climate ({})",
            name(r, placement),
            first.code.as_str()
        );
        let water_now = surface
            .liquid
            .as_ref()
            .is_some_and(|l| *l.kind.value() == LiquidKind::Water);
        if !water_now {
            lost += 1;
        }
    }
    assert_eq!(living, LIVING, "living reference planets");
    assert_eq!(
        lost, LIVING_WITHOUT_WATER_AFTER_OXYGEN,
        "{lost} of {living} living planets lost their liquid water"
    );
}

/// The codes of the ancestors of `id` (itself included) in `graph` that
/// contain `needle`.
fn ancestors_coded(graph: &CauseGraph, id: NodeId, needle: &str) -> BTreeSet<String> {
    let mut pending = vec![id];
    let mut seen = BTreeSet::new();
    let mut found = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            continue;
        }
        let node = graph.node(id).unwrap();
        if node.code.as_str().contains(needle) {
            found.insert(node.code.as_str().to_owned());
        }
        if let Origin::Derived { from } = &node.origin {
            pending.extend(from);
        }
    }
    found
}

fn boiled_off_placements_end_bare() {
    // Study 30 (#697): Tang, Fortney & Murray-Clay 2024's ceiling leaves
    // no envelope (kept fraction under `MIN_ENVELOPE`) to references 6 c
    // and d and 8 d and e. An expected value from the study, not a pin.
    // The boil-off's ceiling and the boiled mass
    // (`planet.envelope.boiled-off`) are in the cause tree of its outputs.
    let mut problems = Vec::new();
    for (reference, letters) in [(5_usize, ["c", "d"]), (7, ["d", "e"])] {
        let r = &references()[reference];
        for letter in letters {
            let (placement, (state, graph)) = r
                .drawn
                .placements
                .iter()
                .zip(r.planets())
                .find(|(p, _)| p.designation.to_string().ends_with(letter))
                .unwrap_or_else(|| panic!("reference {} has no {letter}", reference + 1));
            let who = name(r, placement);
            let kept = state.envelope_fraction.value().get();
            if kept >= MIN_ENVELOPE {
                problems.push(format!("{who}: keeps {kept}"));
            }
            let outputs = [
                state.envelope_fraction.node(),
                state.class.node(),
                state.bulk.mass.node(),
            ];
            let mut boil = BTreeSet::new();
            for node in outputs {
                boil.extend(ancestors_coded(graph, node, "boil"));
            }
            for code in [
                "planet.envelope.boil-off-ceiling",
                "planet.envelope.boiled-off",
            ] {
                if !boil.contains(code) {
                    problems.push(format!(
                        "{who}: kept {kept}; no {code} in its causes, boil nodes found: {boil:?}"
                    ));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// `first_difference` names the first JSON pointer where two values
/// differ, with both values cut short.
#[test]
fn a_difference_names_its_pointer() {
    assert_eq!(
        first_difference(&json!({"a": [1]}), &json!({"a": [1]})),
        None
    );
    assert_eq!(
        first_difference(&json!({"a": {"b": [1, 2]}}), &json!({"a": {"b": [1, 3]}})).as_deref(),
        Some("/a/b/1: 2 vs 3")
    );
    assert_eq!(
        first_difference(&json!([1]), &json!([1, 2])).as_deref(),
        Some("(root): length 1 vs 2")
    );
    assert_eq!(
        first_difference(&json!({"x": 1}), &json!({})).as_deref(),
        Some("/x: 1 vs absent")
    );
    assert_eq!(
        first_difference(&json!({"a/b~": 1}), &json!({"a/b~": 2})).as_deref(),
        Some("/a~1b~0: 1 vs 2")
    );
    let long = json!({"k": "x".repeat(200)});
    let message = first_difference(&json!({"v": long}), &json!({"v": 1})).unwrap();
    assert!(
        message.starts_with("/v: {") && message.ends_with("… vs 1"),
        "{message}"
    );
    // two long strings that differ late: shown from just before the difference
    let (x, y) = ("a".repeat(100) + "x", "a".repeat(100) + "y");
    let twenty = "a".repeat(20);
    assert_eq!(
        first_difference(&json!({ "s": x }), &json!({ "s": y })),
        Some(format!("/s: …{twenty}x\" vs …{twenty}y\""))
    );
}

/// `timelines_difference` names the body and the field, on hand-built
/// timelines (`timeline::fixtures`) altered on purpose: no generation, no
/// `references()`.
#[test]
fn a_timeline_difference_names_the_body_and_the_field() {
    let system = SystemNumber::new(10_001).unwrap();
    let shared: Vec<Timeline> = (1..=2)
        .map(|rank| {
            let mut trace = Trace::new();
            let state = earth_like_fixture(&mut trace, 4.57);
            let keyframe = Keyframe::new(Gyr(4.57), BodyState::Planet(state), &trace).unwrap();
            Timeline::new(
                Designation::planet(system, rank).unwrap(),
                Seed::new(u64::from(rank)),
                ENGINE_VERSION,
                Gyr(4.57),
                vec![keyframe],
            )
            .unwrap()
        })
        .collect();
    assert_eq!(timelines_difference(&shared, &shared), None);

    let fewer = &shared[..shared.len() - 1];
    assert_eq!(
        timelines_difference(fewer, &shared),
        Some(format!("{} timelines vs {}", fewer.len(), shared.len()))
    );

    let mut later = shared.clone();
    later[1].present = Gyr(shared[1].present.0 + 1.0);
    let message = timelines_difference(&later, &shared).unwrap();
    assert!(
        message.starts_with(&format!("{}: /present: ", shared[1].body)),
        "{message}"
    );

    let mut nan = shared.clone();
    nan[1].present = Gyr(f64::NAN);
    assert_eq!(
        timelines_difference(&nan, &nan),
        Some(format!(
            "{}: unequal but serialised the same (a NaN?)",
            shared[1].body
        ))
    );
}

/// The zonal climate of a planet, which every reference planet with a
/// surface that is not tidally locked has (#604; none is out of the
/// seasonal balance's domain, #1145).
fn zonal(state: &PlanetState) -> Option<&ZonalClimate> {
    state.surface.as_ref().and_then(|s| s.zonal.as_ref())
}

/// Every reference planet with an unlocked surface publishes a zonal
/// climate, and a synchronous one none (its climate reads it locked,
/// `planet.spin.locked`, #604): none is out of the seasonal balance's
/// domain (#1145), and a giant has no surface.
fn every_unlocked_surface_has_a_zonal_climate() {
    let mut checked = 0;
    for (_, r, placement, state, _) in planets() {
        let synchronous = matches!(state.spin.state.value(), SpinState::Synchronous { .. });
        match &state.surface {
            Some(_) => {
                assert_eq!(
                    zonal(state).is_some(),
                    !synchronous,
                    "{}",
                    name(r, placement)
                );
                checked += usize::from(!synchronous);
            }
            None => assert!(zonal(state).is_none(), "{}", name(r, placement)),
        }
    }
    assert!(checked > 0, "no reference planet has an unlocked surface");
}

/// Every reference planet's spin agrees with its state (#604): a
/// synchronous one turns once per orbit and a resonant one `orbit/spin`
/// times its period, exactly; a free one is whatever the tides left.
fn every_held_spin_has_the_period_of_its_state() {
    let mut held = 0;
    for (_, r, placement, state, _) in planets() {
        let period = *state.spin.rotation_period.value();
        let orbital = *state.orbit.period.value();
        match *state.spin.state.value() {
            SpinState::Synchronous { .. } => {
                assert_eq!(period, orbital, "{}", name(r, placement));
                held += 1;
            }
            resonant @ SpinState::Resonant { .. } => {
                assert_eq!(
                    Some(period),
                    resonant.period(orbital),
                    "{}",
                    name(r, placement)
                );
                held += 1;
            }
            _ => {}
        }
        assert_eq!(
            state.spin.validate(&state.orbit),
            Ok(()),
            "{}",
            name(r, placement)
        );
    }
    assert!(held > 0, "no reference planet is held by its star's tides");
}

/// Every surface is one terrain unit over the whole of it (#957), or two
/// when an icy moon of a Laplace chain also carries a tidal episode
/// (#965), the larger share first. Each is renewed
/// the way its regime allows and no older than its planet: plates at
/// their sourced age, an episodic or a heat-pipe regime drawn within
/// their sourced ranges (`science::surface_age`, #982), a stagnant lid by
/// its formation or a liquid cycle, the formation at a drawn share of the
/// planet's age; an ice crust by its ice lid whatever the regime (#560).
fn every_surface_has_its_terrain_units() {
    let mut renewals = BTreeSet::new();
    for (_, r, placement, state, _) in planets() {
        let Some(surface) = &state.surface else {
            continue;
        };
        let who = name(r, placement);
        let units = surface.terrain.units.as_slice();
        let planet = state.age.value().0;
        let kinds: Vec<Renewal> = units.iter().map(|u| *u.renewal.value()).collect();
        let unit = match (units, kinds.as_slice()) {
            ([unit], _) => unit,
            // The unit is found by its renewal: a weak tide leaves the lid first.
            ([_, _], [Renewal::TidalEpisode, Renewal::IceLid])
            | ([_, _], [Renewal::IceLid, Renewal::TidalEpisode]) => {
                let at = kinds.iter().position(|k| *k == Renewal::IceLid).unwrap();
                &units[at]
            }
            _ => panic!("{who}: {:?}", surface.terrain),
        };
        let total: f64 = units.iter().map(|u| u.share.value().get()).sum();
        assert!((total - 1.0).abs() < 1e-12, "{who}: shares sum to {total}");
        assert!(
            units
                .windows(2)
                .all(|w| w[0].share.value().get() >= w[1].share.value().get()),
            "{who}: not ordered by share"
        );
        assert!(
            units.iter().all(|u| u.age.value().0 <= planet),
            "{who}: a unit older than its planet"
        );
        let age = unit.age.value().0;
        let renewal = *unit.renewal.value();
        match *surface.regime.value() {
            // An ice crust renews itself whatever the silicates do (#560).
            _ if renewal == Renewal::IceLid => {
                // At most the stagnant share, which the ice lid shortens.
                let high = STAGNANT_AGE_SHARE[1] * planet;
                assert!(age <= high, "{who}: {age}");
            }
            TectonicRegime::Plates => {
                assert_eq!(renewal, Renewal::Plates, "{who}");
                assert_eq!(age, PLATES_SURFACE_AGE.0, "{who}");
            }
            TectonicRegime::Episodic => {
                assert_eq!(renewal, Renewal::Episodic, "{who}");
                assert!(within(age, EPISODIC_SURFACE_AGE, planet), "{who}: {age}");
            }
            TectonicRegime::HeatPipe => {
                assert_eq!(renewal, Renewal::HeatPipe, "{who}");
                assert!(within(age, HEAT_PIPE_SURFACE_AGE, planet), "{who}: {age}");
            }
            _ => match renewal {
                Renewal::Formation => {
                    let [low, high] = STAGNANT_AGE_SHARE.map(|share| Gyr(share * planet));
                    assert!(within(age, [low, high], planet), "{who}: {age}");
                }
                Renewal::LiquidCycle => {}
                other => panic!("{who}: a stagnant lid renewed by {other:?}"),
            },
        }
        renewals.insert(format!("{renewal:?}"));
    }
    // A regression net on the shared references: every regime is
    // reached (the bound by a young planet's age is a tier-1 test,
    // `terrain_tests.rs`).
    for kind in ["Episodic", "Formation", "HeatPipe", "Plates"] {
        assert!(renewals.contains(kind), "{kind} not reached: {renewals:?}");
    }
}

/// Every surface publishes its impacts against the Moon's (#958): the law
/// of `science::impacts` at the state's own star, orbit and bulk, the flux
/// under its ceiling and the crater under the one the fastest impact
/// gives. A giant has no surface, so no impacts.
fn every_surface_has_its_orbits_impacts() {
    use science::impacts::{MOST_IMPACTS, crater_ceiling, rates};
    let mut surfaces = 0;
    for (_, r, placement, state, _) in planets() {
        let Some(surface) = &state.surface else {
            continue;
        };
        surfaces += 1;
        let who = name(r, placement);
        let gravity = *state.bulk.surface_gravity.value();
        let law = rates(
            *state.sources.primary().mass.value(),
            *state.orbit.semi_major_axis.value(),
            gravity,
            (*state.bulk.radius.value()).into(),
            // The shared references are planets, which no host focuses.
            science::units::MetrePerSecond(0.0),
        );
        let (flux, scale) = (
            surface.impacts.flux.value(),
            surface.impacts.crater_scale.value(),
        );
        // A wiring net: the published values are the law's at the state's
        // own inputs; the law's values are tested against sources in tier 1.
        assert_eq!(*flux, law.flux, "{who}");
        assert_eq!(*scale, law.crater_scale, "{who}");
        assert!(
            flux.0 > 0.0 && flux.0 <= MOST_IMPACTS,
            "{who}: flux {}",
            flux.0
        );
        let ceiling = crater_ceiling(gravity).0;
        assert!(
            scale.0 > 0.0 && scale.0 <= ceiling * (1.0 + 1e-12),
            "{who}: crater {} over {ceiling}",
            scale.0
        );
    }
    assert!(surfaces > 0, "no reference planet has a surface");
}

/// Whether `age`, Ga, lies in the range the engine draws it from, each
/// bound no older than the planet.
fn within(age: f64, [low, high]: [Gyr; 2], planet: f64) -> bool {
    (low.0.min(planet)..=high.0.min(planet)).contains(&age)
}

/// Definition: how far the 12-step means of a band's land and sea may
/// differ, K (mapgen1's condition, 10^-6 K).
const EQUAL_MEANS_K: f64 = 1e-6;

/// For each band, the 12-step mean of the land equals that of the sea.
/// It holds by construction, and only while three things stay true:
///
/// 1. one co-albedo per band, shared by both columns (the ice the annual
///    solve placed, not each column's own);
/// 2. no non-linear term of a single column: no sea floor, no seasonal
///    ice or snow (a column that froze or melted by itself would carry a
///    different mean);
/// 3. equal-time steps (a step weighted by anything but its duration
///    would bias a mean).
///
/// The law is tested in tier 1 by `science`'s test of the same name
/// (`energy_balance::seasonal_tests::land_and_sea_annual_means_are_equal`);
/// this checks it holds on every published planet of the references.
fn land_and_sea_annual_means_are_equal() {
    let mut both = 0;
    for (_, r, placement, state, _) in planets() {
        let Some(zonal) = zonal(state) else { continue };
        // With no ocean or all ocean the absent column copies the present
        // one: only a planet with both is a check.
        let share = state
            .surface
            .as_ref()
            .and_then(|surface| surface.water.ocean_share.as_ref())
            .map_or(0.0, |share| share.value().get());
        if 0.0 < share && share < 1.0 {
            both += 1;
        }
        let profile = zonal.profile.value();
        for band in 0..ZONAL_BANDS {
            let mean = |t: &dyn Fn(usize) -> f64| (0..SEASON_STEPS).map(t).sum::<f64>() / 12.0;
            let land = mean(&|k| profile.land(band, k).0);
            let sea = mean(&|k| profile.sea(band, k).0);
            assert!(
                (land - sea).abs() <= EQUAL_MEANS_K,
                "{} band {band}: land {land} K, sea {sea} K",
                name(r, placement)
            );
        }
    }
    assert!(
        both > 0,
        "no reference planet has both a land and a sea column"
    );
}

/// Definition: the cells per face side of the grid the map checks lay
/// their profile on (1 536 cells): coarse on purpose, the quadrature
/// term of each check measures what that costs.
const CHECK_GRID: u32 = 16;

/// The grid's area-weighted mean of `rows` read at each cell's `x`
/// ([`band_value`]), minus the interpolant's exact mean over `x`
/// (`x = sin φ` is uniform in area): the quadrature error of the grid,
/// computed on the profile itself. The interpolant is piecewise linear
/// between band centres and extended linearly beyond the outermost ones,
/// so its exact integral is the trapezoids between `-1`, the inner
/// centres and `1`.
fn quadrature_error(grid: &Grid, rows: &[f64; ZONAL_BANDS]) -> f64 {
    let (mut sum, mut total) = (0.0, 0.0);
    for k in 0..grid.cell_count() {
        sum += grid.area(k) * band_value(rows, grid.point(k)[2]);
        total += grid.area(k);
    }
    let centre = |i: usize| -1.0 + (i as f64 + 0.5) * BAND_WIDTH;
    let mut knots = vec![-1.0];
    knots.extend((1..ZONAL_BANDS - 1).map(centre));
    knots.push(1.0);
    let exact: f64 = knots
        .windows(2)
        .map(|w| (w[1] - w[0]) * (band_value(rows, w[0]) + band_value(rows, w[1])) / 2.0)
        .sum::<f64>()
        / 2.0;
    (sum / total - exact).abs()
}

/// The map's annual mean, with the height term added back, is the
/// timeline's global mean surface temperature, within the interpolation
/// error between bands plus the grid's quadrature. A hand-built height
/// ramp and `relief::sea_mask` lay land and sea; neither moves an annual
/// mean (the land and sea rows have equal annual means), so only the
/// numerics can. The tolerance is derived in
/// `docs/science/surface-temperature.md`, "The check of the map's mean":
/// `M` is the largest second difference of the annual band means over
/// `h^2`; 35/36 of the area is interior (`h^2 M / 8 + h^2 M / 24`), 1/36
/// polar, extrapolated (`3 h^2 M / 8 + h^2 M / 24`).
fn the_map_mean_matches_the_global_mean() {
    let grid = Grid::new(CHECK_GRID);
    let h = BAND_WIDTH;
    let mut checked = 0;
    let mut in_range = Vec::new();
    let mut no_forcing = Vec::new();
    let mut synchronous = Vec::new();
    let mut hottest: Vec<(String, f32)> = Vec::new();
    for (_, r, placement, state, _) in planets() {
        if matches!(state.spin.state.value(), SpinState::Synchronous { .. }) {
            synchronous.push(name(r, placement));
        }
        let Ok(forcing) = Forcing::read(state) else {
            no_forcing.push(name(r, placement));
            continue;
        };
        let surface = state.surface.as_ref().unwrap();
        let share = surface.water.ocean_share.as_ref().map(|s| *s.value());
        let radius = Metre::from(*state.bulk.radius.value());
        // A ramp over the cell index in a prime stride: land and sea,
        // from -4 km to +4 km, in no relation to the latitude.
        let height: Vec<f32> = (0..grid.cell_count())
            .map(|k| ((k * 37) % 101) as f32 * 80.0 - 4000.0)
            .collect();
        let sea = sea_mask(&grid, &height, share);
        let map = steps(
            &forcing,
            &grid,
            &height,
            &sea,
            &sea_distance(&grid, radius, &sea),
        );
        // The stored range: a planet is out of it only when a step value
        // lies outside `TEMPERATURE_RANGE` (20 to 4300 K).
        let (low, high) = TEMPERATURE_RANGE;
        let some_step_outside = (0..SEASON_STEPS)
            .flat_map(|st| (0..grid.cell_count()).map(move |k| (st, k)))
            .any(|(st, k)| !(low..=high).contains(&map.at(st, k)));
        let top = (0..SEASON_STEPS)
            .flat_map(|st| (0..grid.cell_count()).map(move |k| (st, k)))
            .map(|(st, k)| map.at(st, k))
            .fold(f32::MIN, f32::max);
        match seasons(&map, *state.year.value())
            .and_then(|seasons| fields(&seasons, &forcing, &grid, &sea))
        {
            Ok(_) => {
                in_range.push(name(r, placement));
                hottest.push((name(r, placement), top));
                assert!(!some_step_outside, "{}", name(r, placement));
            }
            Err(ClimateError::TemperatureOutOfRange { .. }) => {
                assert!(some_step_outside, "{}", name(r, placement));
            }
            Err(error) => panic!("{}: {error}", name(r, placement)),
        }
        let (mut sum, mut total) = (0.0, 0.0);
        for k in 0..grid.cell_count() {
            let annual = (0..SEASON_STEPS)
                .map(|s| f64::from(map.at(s, k)))
                .sum::<f64>()
                / SEASON_STEPS as f64;
            // The datum's temperature: the height term added back on
            // land only (a sea cell is not cooled with depth).
            let datum = if sea[k] == 1 {
                annual
            } else {
                annual + forcing.lapse * f64::from(height[k])
            };
            sum += grid.area(k) * datum;
            total += grid.area(k);
        }
        let mean = sum / total;
        let published = surface.climate.surface_temperature.value().0;
        let zonal = zonal(state).unwrap().profile.value();
        let annual: [f64; ZONAL_BANDS] = std::array::from_fn(|b| {
            (0..SEASON_STEPS).map(|s| zonal.land(b, s).0).sum::<f64>() / SEASON_STEPS as f64
        });
        let m = (1..ZONAL_BANDS - 1)
            .map(|b| (annual[b - 1] - 2.0 * annual[b] + annual[b + 1]).abs() / (h * h))
            .fold(0.0, f64::max);
        let interior = h * h * m / 8.0 + h * h * m / 24.0;
        let polar = 3.0 * h * h * m / 8.0 + h * h * m / 24.0;
        let tolerance = 35.0 / 36.0 * interior + polar / 36.0 + quadrature_error(&grid, &annual);
        eprintln!(
            "{}: map {mean:.4} K, timeline {published:.4} K, gap {:.4} K, tolerance {tolerance:.4} K (M {m:.1})",
            name(r, placement),
            (mean - published).abs()
        );
        assert!(
            (mean - published).abs() <= tolerance,
            "{}: the map's mean {mean} K, the timeline's {published} K, tolerance {tolerance} K",
            name(r, placement)
        );
        checked += 1;
    }
    assert!(checked > 0, "no reference planet has a zonal climate");
    assert!(
        !in_range.is_empty(),
        "no reference planet fits the stored range"
    );
    // The hot runaways (#841): a regression net pinned from the current
    // output, under the published top, 4300 K. Seed 8's planet d left it
    // at system engine 48 (#1100: its host went from 2.16 to 1.59 M☉,
    // 1470 K; decided 2026-12-08). Since system engine 69 (#604) the
    // star's tides lock seed 6's b and c, whose hottest steps (3455.7 to
    // 3804.8 K) reached nearest the top: they have no zonal climate, so
    // no map to range, and are allowed out while synchronous. The net now
    // holds the hottest unlocked reference planet, seed 6's f, whose
    // hottest step is 2197.7 K: no unlocked reference planet reaches
    // above about 2200 K, so the range from there to 4300 K is no longer
    // exercised in tier 2 until the locked profile (#325) maps b and c.
    let (name_of_hottest, top) = hottest
        .iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a planet in the stored range");
    assert_eq!(name_of_hottest, "MGS 43177 f (seed 6)", "{hottest:?}");
    // Calibration: the pinned hottest step, 2197.65 K, within 1 K.
    assert!((top - 2197.65).abs() < 1.0, "{top}");
    assert!(*top < TEMPERATURE_RANGE.1, "{top}");
    for locked in ["MGS 43177 b (seed 6)", "MGS 43177 c (seed 6)"] {
        assert!(
            in_range.iter().any(|n| n == locked) || synchronous.iter().any(|n| n == locked),
            "{locked} is neither in the stored range nor synchronous (without a \
             zonal climate: {no_forcing:?})"
        );
    }
}

/// The area share of the cells inside a cap or belt edge, all cells
/// counted (land and sea), against the zone the edge bounds, `1 - x` for
/// a cap and `x` for a belt (`x = sin φ`, uniform in area), within the
/// grid's quadrature: the area of the cells that straddle the edge's
/// latitude, the only ones a centre can misclassify.
fn the_sea_ice_bounds_its_zone() {
    let grid = Grid::new(CHECK_GRID);
    let sphere = 4.0 * std::f64::consts::PI;
    let mut checked = 0;
    for (_, r, placement, state, _) in planets() {
        let Ok(forcing) = Forcing::read(state) else {
            continue;
        };
        let (edge, zone) = match forcing.ice_edge {
            IceEdge::Cap { x } => (x, 1.0 - x),
            IceEdge::Belt { x } => (x, x),
            _ => continue,
        };
        let radius = Metre::from(*state.bulk.radius.value());
        let cells = grid.cell_count();
        let height = vec![0.0_f32; cells];
        let sea = vec![1_u8; cells];
        let map = steps(
            &forcing,
            &grid,
            &height,
            &sea,
            &sea_distance(&grid, radius, &sea),
        );
        let seasons = seasons(&map, *state.year.value()).unwrap();
        let stored = fields(&seasons, &forcing, &grid, &sea).unwrap();
        let (_, ice) = &stored[5];
        let Values::U8(ice) = &ice.values else {
            panic!("the sea ice is u8")
        };
        assert_eq!(SEA_ICE, "climate.sea-ice");
        let inside: f64 = (0..cells)
            .filter(|&k| ice[k] == 1)
            .map(|k| grid.area(k))
            .sum::<f64>()
            / sphere;
        // The straddlers: cells whose corners lie on both sides of the
        // edge's |x|.
        let straddling: f64 = (0..cells)
            .filter(|&k| {
                let (face, i, j) = (
                    k / (CHECK_GRID * CHECK_GRID) as usize,
                    k % CHECK_GRID as usize,
                    k / CHECK_GRID as usize % CHECK_GRID as usize,
                );
                let zs: Vec<f64> = [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)]
                    .iter()
                    .map(|(dx, dy)| grid.point_at(face, i as f64 + dx, j as f64 + dy)[2].abs())
                    .collect();
                zs.iter().any(|&z| z < edge) && zs.iter().any(|&z| z >= edge)
            })
            .map(|k| grid.area(k))
            .sum::<f64>()
            / sphere;
        eprintln!(
            "{}: ice {inside:.4}, zone {zone:.4}, tolerance {straddling:.4}",
            name(r, placement)
        );
        assert!(
            (inside - zone).abs() <= straddling,
            "{}: the ice covers {inside} of the area, its zone {zone}, tolerance {straddling}",
            name(r, placement)
        );
        checked += 1;
    }
    assert!(checked > 0, "no reference planet has a cap or a belt");
}

/// The band holding `x`, `-1 <= x <= 1`.
fn band_of(x: f64) -> usize {
    (((x + 1.0) / 2.0 * ZONAL_BANDS as f64) as usize).min(ZONAL_BANDS - 1)
}

/// For a cap or a belt, the band holding the edge is where the 12-step
/// land mean crosses `ICE_LINE_TEMPERATURE`, to one band: the ice edge
/// and the profile are one solve. Only wet planets publish an edge.
fn the_ice_edge_is_where_the_profile_crosses_t_ice() {
    let mut checked = 0;
    for (_, r, placement, state, _) in planets() {
        let Some(zonal) = zonal(state) else { continue };
        let profile = zonal.profile.value();
        let annual = |band: usize| {
            (0..SEASON_STEPS)
                .map(|k| profile.land(band, k).0)
                .sum::<f64>()
                / SEASON_STEPS as f64
        };
        let northern = ZONAL_BANDS / 2..ZONAL_BANDS;
        let (edge, crossing) = match zonal.ice_edge.value() {
            // Ice poleward of the edge: the first band colder than the
            // ice line, going north.
            IceEdge::Cap { x } => (
                *x,
                northern
                    .clone()
                    .find(|b| annual(*b) < ICE_LINE_TEMPERATURE.0),
            ),
            // Ice equatorward of the edge: the first band warmer than it.
            IceEdge::Belt { x } => (
                *x,
                northern
                    .clone()
                    .find(|b| annual(*b) >= ICE_LINE_TEMPERATURE.0),
            ),
            _ => continue,
        };
        let crossing = crossing.unwrap_or(ZONAL_BANDS);
        let held = band_of(edge);
        assert!(
            crossing.abs_diff(held) <= 1,
            "{}: the edge x = {edge} is in band {held}, the profile crosses at {crossing}",
            name(r, placement)
        );
        checked += 1;
    }
    println!("the ice edge was checked on {checked} cap or belt planets");
    // A body that lays no ice publishes no edge, so only wet planets are
    // counted: the references must hold at least one.
    assert!(checked > 0, "no reference planet has a cap or a belt");
}

/// One `planet.surface.zonal.profile` node per published planet and moon
/// in the reference's trace, each planet's own: the trial solves and the probes
/// run no seasonal solve.
fn the_seasonal_solve_runs_once_per_planet() {
    for r in references() {
        let published = r
            .planets()
            .chain(r.moons())
            .filter(|(state, _)| zonal(state).is_some())
            .count();
        let profiles: Vec<NodeId> = (0..r.trace.len())
            .map(node_id)
            .filter(|id| r.trace.node(*id).unwrap().code.as_str() == "planet.surface.zonal.profile")
            .collect();
        assert_eq!(profiles.len(), published, "{:?}", r.inputs.seed);
    }
}

/// Every `planet.surface.zonal.diffusion` node of the references is
/// derived from a `planet.climate.surface-temperature` node: the
/// diffusion reads the air's heat capacity at the global mean surface
/// temperature (#828), so its cause tree names it.
fn the_diffusion_reads_the_surface_temperature() {
    let mut checked = 0;
    for r in references() {
        for id in (0..r.trace.len()).map(node_id) {
            let node = r.trace.node(id).unwrap();
            if node.code.as_str() != "planet.surface.zonal.diffusion" {
                continue;
            }
            let Origin::Derived { from } = &node.origin else {
                panic!("a diffusion node is a leaf: {node:?}");
            };
            assert!(
                from.iter()
                    .any(|cause| r.trace.node(*cause).unwrap().code.as_str()
                        == "planet.climate.surface-temperature"),
                "{:?}: {node:?}",
                r.inputs.seed
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "no reference planet records a diffusion");
}

/// Definition: the model's own annual contrast from the equator to the
/// pole of Earth, 44.5 K, which tier 1 pins as a check against NCC81
/// (`science`'s `earth_annual_contrast_is_a_check`;
/// `docs/science/energy-balance-climate.md`, "What it checks on
/// Earth"). The earth-like reference, which has Earth's day, stays near it.
const MODEL_EARTH_CONTRAST_K: f64 = 44.5;

/// Definition: how far the earth-like reference's contrast may stray from
/// the model's Earth's, 5 %: its air, albedo and light are its own (43.2 K
/// at system engine 117).
const EARTH_CONTRAST_TOLERANCE: f64 = 0.05;

/// A regression net on the profile of the earth-like reference planet,
/// not a check against a source: its annual contrast from the equator to
/// the pole is near the model's Earth's, whose day it has (#1533); the
/// bands' mean is its published temperature; and
/// its northern land is warmer in July than in January (step 3 starts at
/// the June solstice, step 9 at the December one).
fn the_earth_like_profile() {
    let earth_like = ArchetypeId(Code::of("earth-like"));
    let r = &references()[EARTH_LIKE_REFERENCE];
    let (placement, state) = r
        .drawn
        .placements
        .iter()
        .zip(r.planets().map(|(state, _)| state))
        .find(|(p, _)| p.trial.archetype.as_ref() == Some(&earth_like))
        .expect("the reference asks an earth-like");
    let zonal = zonal(state).expect("an earth-like has a surface");
    let profile = zonal.profile.value();
    let annual = |band: usize| {
        (0..SEASON_STEPS)
            .map(|k| profile.land(band, k).0)
            .sum::<f64>()
            / SEASON_STEPS as f64
    };
    let half = ZONAL_BANDS / 2;
    let equator = (annual(half - 1) + annual(half)) / 2.0;
    let poles = (annual(0) + annual(ZONAL_BANDS - 1)) / 2.0;
    let contrast = equator - poles;
    let surface = state.surface.as_ref().unwrap();
    let rotation = state.spin.rotation_period.value().0;
    println!(
        "{}: rotation {rotation:.3} d, ice edge {:?}, ice share {:.3}, \
         equator {equator:.2} K, poles {poles:.2} K, contrast {contrast:.2} K",
        name(r, placement),
        zonal.ice_edge.value(),
        zonal.ice_share.value().get(),
    );
    // It has Earth's day (#1533), so the diffusion is about Earth's and so
    // is the contrast; at 0.062 d, its drawn day before, it was past it.
    assert!(
        (contrast / MODEL_EARTH_CONTRAST_K - 1.0).abs() < EARTH_CONTRAST_TOLERANCE,
        "contrast {contrast:.2} K"
    );
    let mean = (0..ZONAL_BANDS).map(annual).sum::<f64>() / ZONAL_BANDS as f64;
    assert!(
        (mean - surface.climate.surface_temperature.value().0).abs() <= EQUAL_MEANS_K,
        "the bands' mean {mean} K is the published temperature"
    );
    let july: f64 = (half..ZONAL_BANDS).map(|b| profile.land(b, 3).0).sum();
    let january: f64 = (half..ZONAL_BANDS).map(|b| profile.land(b, 9).0).sum();
    assert!(july > january, "July {july}, January {january}");
}

/// #1011: every reference planet with a surface publishes whether
/// liquid water can stand there, true from water's triple-point pressure
/// (IAPWS R10-06(2009), `science::water::TRIPLE_POINT_PRESSURE`), false
/// below it and without air; under an air, its cause is the surface
/// pressure. The system records it on every surface it publishes. The
/// references' false side is their airless bodies: none has air below
/// the triple point (the threshold itself is tier 1's, in `system`).
fn every_surface_says_whether_water_can_be_liquid() {
    let mut seen = [false; 2];
    for (_, r, placement, state, graph) in planets() {
        let Some(surface) = &state.surface else {
            continue;
        };
        let what = name(r, placement);
        let flag = surface.water.can_be_liquid.expect(&what);
        let air = surface.atmosphere.as_ref();
        let liquid = air.is_some_and(|a| {
            Pascal::from(*a.surface_pressure.value()).0 >= TRIPLE_POINT_PRESSURE.0
        });
        assert_eq!(*flag.value(), liquid, "{what}");
        if let Some(a) = air {
            assert_eq!(
                graph.node(flag.node()).expect(&what).origin,
                Origin::Derived {
                    from: vec![a.surface_pressure.node()]
                },
                "{what}"
            );
        }
        seen[usize::from(liquid)] = true;
    }
    assert_eq!(seen, [true, true], "both sides among the references");
}

/// The code every node of the water cycle starts with.
const WATER_PREFIX: &str = "planet.surface.zonal.water";

/// Whether the water cycle runs on `state`: a zonal climate over a
/// positive surface pressure and a positive ocean share, as
/// `system::planet::water_runs` decides.
fn water_should_run(state: &PlanetState) -> bool {
    let Some(surface) = &state.surface else {
        return false;
    };
    zonal(state).is_some()
        && surface
            .atmosphere
            .as_ref()
            .is_some_and(|a| a.surface_pressure.value().0 > 0.0)
        && surface
            .water
            .ocean_share
            .is_some_and(|share| share.value().get() > 0.0)
}

/// Every reference planet whose surface has a zonal climate, a positive
/// surface pressure and a positive ocean share has a water cycle; every
/// other has none and no `planet.surface.zonal.water` node.
fn every_water_sea_has_a_water_cycle() {
    let mut with = 0;
    for (_, r, placement, state, graph) in planets() {
        let water = zonal(state).and_then(|z| z.water.as_ref());
        let nodes = graph
            .nodes
            .iter()
            .filter(|n| n.code.as_str().starts_with(WATER_PREFIX))
            .count();
        assert_eq!(
            water.is_some(),
            water_should_run(state),
            "{}",
            name(r, placement)
        );
        if water.is_some() {
            with += 1;
            assert!(nodes > 0, "{}", name(r, placement));
        } else {
            assert_eq!(nodes, 0, "{}", name(r, placement));
        }
    }
    assert!(with > 0, "no reference planet has a water cycle");
}

/// Definition: how far the mean of a step's net flux may stray from 0,
/// as a share of the step's mean evaporation (rounding, as the engine's
/// own conservation test allows).
const WATER_BALANCE_TOLERANCE: f64 = 1e-12;

/// Water is conserved: at every step the mean of P - E over the bands
/// (equal in `x = sin(latitude)`, so a plain mean) is 0 within
/// `WATER_BALANCE_TOLERANCE` of the step's mean E, and no band's E + (P -
/// E) falls below 0 by more than the contract's `PRECIPITATION_MARGIN` of
/// its E (read before `ZonalWater::precipitation` floors it at 0).
fn the_water_cycle_balances() {
    for (_, r, placement, state, _) in planets() {
        let Some(water) = zonal(state).and_then(|z| z.water.as_ref()) else {
            continue;
        };
        let water = water.value();
        for step in 0..SEASON_STEPS {
            let bands = ZONAL_BANDS as f64;
            let evaporation = (0..ZONAL_BANDS)
                .map(|b| water.evaporation(b, step).0)
                .sum::<f64>()
                / bands;
            let net = (0..ZONAL_BANDS).map(|b| water.net(b, step).0).sum::<f64>() / bands;
            assert!(
                net.abs() <= WATER_BALANCE_TOLERANCE * evaporation,
                "{} step {step}: mean P - E {net:e}, mean E {evaporation:e}",
                name(r, placement)
            );
            for band in 0..ZONAL_BANDS {
                let (e, n) = (water.evaporation(band, step).0, water.net(band, step).0);
                assert!(
                    e + n >= -PRECIPITATION_MARGIN * e,
                    "{} band {band} step {step}: E {e:e}, P - E {n:e}",
                    name(r, placement)
                );
            }
        }
    }
}

/// The node `id` of `graph`.
fn graph_node(graph: &CauseGraph, id: NodeId) -> &Node {
    graph.node(id).expect("a cause exists")
}

/// The causes of `node` that carry `code`.
fn causes_with<'a>(graph: &'a CauseGraph, node: &Node, code: &str) -> Vec<&'a Node> {
    let Origin::Derived { from } = &node.origin else {
        panic!("{node:?} is a leaf");
    };
    from.iter()
        .map(|id| graph_node(graph, *id))
        .filter(|cause| cause.code.as_str() == code)
        .collect()
}

/// The CO2 the climate leaves is a step of the pressure tree (#526,
/// #1265): the `planet.climate.air.co2` node of every planet with an
/// atmosphere derives from one `planet.climate.air.co2-change` node and
/// at most one other cause, the bare air's CO2, and its value is their
/// sum. The tolerance is the rounding of that sum (a definition).
fn the_settled_co2_is_the_bare_co2_plus_its_change() {
    let (mut checked, mut moved) = (0, 0);
    for (_, r, placement, state, graph) in planets() {
        let Some(air) = state.surface.as_ref().and_then(|s| s.atmosphere.as_ref()) else {
            continue;
        };
        let Some(co2) = air.partial.get(&Gas::Co2) else {
            continue;
        };
        let node = graph_node(graph, co2.node());
        if node.code.as_str() != "planet.climate.air.co2" {
            continue;
        }
        let name = name(r, placement);
        let value = |n: &Node| match n.value {
            NodeValue::Number { value, .. } => value,
            _ => panic!("{name}: {n:?} is not a number"),
        };
        let change = causes_with(graph, node, "planet.climate.air.co2-change");
        assert_eq!(change.len(), 1, "{name}");
        let Origin::Derived { from } = &node.origin else {
            panic!("{name}: the settled CO2 is derived");
        };
        assert!(from.len() <= 2, "{name}: {from:?}");
        let bare: f64 = from
            .iter()
            .map(|id| graph_node(graph, *id))
            .filter(|n| n.code.as_str() != "planet.climate.air.co2-change")
            .inspect(|n| {
                // The bare air's CO2 partial, not the outgassed or frozen CO2.
                let code = n.code.as_str();
                assert!(
                    ["planet.air.kept.co2", "planet.air.trapped.co2"].contains(&code),
                    "{name}: {code}"
                );
            })
            .map(value)
            .sum();
        let (settled, step) = (value(node), value(change[0]));
        assert!(
            (bare + step - settled).abs() <= 4.0 * f64::EPSILON * settled.abs().max(bare.abs()),
            "{name}: {bare} + {step} != {settled}"
        );
        checked += 1;
        moved += usize::from(step != 0.0);
    }
    assert!(checked > 0 && moved > 0, "{checked} checked, {moved} moved");
}

/// Each `planet.surface.zonal.water` node is derived from the seasonal
/// profile, the surface pressure, the surface light, the Hadley edge, the
/// flux equator, the efficiency, the available energy, the cap and clamp
/// nodes and the ocean share. The available energy and the `bounded`
/// count cite the profile, the Hadley edge, the ocean share, the ice
/// edge, the pressure and the dry gases, and `available` the `bounded`
/// node too (the ocean's divergence is taken off it); the `limited`
/// count cites the profile, the pressure, the dry gases, the efficiency
/// and the available energy, and the cap, the clamp and the water node
/// cite it; the surface
/// light, re-run at the settled air and ice, cites the ice edge and not
/// the published bond albedo.
fn the_water_node_cites_its_causes() {
    let mut checked = 0;
    for (_, r, placement, state, graph) in planets() {
        let Some(zonal) = zonal(state) else { continue };
        let Some(water) = &zonal.water else { continue };
        let surface = state.surface.as_ref().unwrap();
        let node = graph_node(graph, water.node());
        assert_eq!(node.code.as_str(), WATER_PREFIX);
        let Origin::Derived { from } = &node.origin else {
            panic!("{}: a water node is derived", name(r, placement));
        };
        let pressure = surface.atmosphere.as_ref().unwrap().surface_pressure.node();
        let ocean = surface.water.ocean_share.unwrap().node();
        for expected in [zonal.profile.node(), pressure, ocean] {
            assert!(from.contains(&expected), "{}", name(r, placement));
        }
        for code in [
            "surface-light",
            "hadley-edge",
            "flux-equator",
            "efficiency",
            "available",
            "bounded",
            "limited",
            "capped",
            "clamped",
        ] {
            let code = format!("{WATER_PREFIX}.{code}");
            assert_eq!(
                causes_with(graph, node, &code).len(),
                1,
                "{}: {code}",
                name(r, placement)
            );
        }
        let available = causes_with(graph, node, &format!("{WATER_PREFIX}.available"))[0];
        let bounded = causes_with(graph, node, &format!("{WATER_PREFIX}.bounded"))[0];
        let id_of = |code: &str| {
            *from
                .iter()
                .find(|id| {
                    graph_node(graph, **id).code.as_str() == format!("{WATER_PREFIX}.{code}")
                })
                .unwrap()
        };
        let (hadley, bounded_id) = (id_of("hadley-edge"), id_of("bounded"));
        let mut inputs = vec![
            zonal.profile.node(),
            hadley,
            ocean,
            zonal.ice_edge.node(),
            pressure,
        ];
        inputs.extend(
            surface
                .atmosphere
                .as_ref()
                .unwrap()
                .partial
                .iter()
                .filter(|(gas, _)| **gas != Gas::H2o)
                .map(|(_, weight)| weight.node()),
        );
        for (label, cause, extra) in [("available", available, true), ("bounded", bounded, false)] {
            let Origin::Derived { from } = &cause.origin else {
                panic!("{}: {label} is derived", name(r, placement));
            };
            for input in &inputs {
                assert!(
                    from.contains(input),
                    "{}: {label} lacks {input:?}",
                    name(r, placement)
                );
            }
            assert_eq!(
                from.contains(&bounded_id),
                extra,
                "{}: {label} and the bound",
                name(r, placement)
            );
        }
        let limited = causes_with(graph, node, &format!("{WATER_PREFIX}.limited"))[0];
        let limited_id = id_of("limited");
        let Origin::Derived { from: limited_from } = &limited.origin else {
            panic!("{}: limited is derived", name(r, placement));
        };
        let mut limited_inputs = vec![
            zonal.profile.node(),
            pressure,
            id_of("efficiency"),
            id_of("available"),
        ];
        limited_inputs.extend(inputs[5..].iter().copied());
        for input in &limited_inputs {
            assert!(
                limited_from.contains(input),
                "{}: limited lacks {input:?}",
                name(r, placement)
            );
        }
        for code in ["capped", "clamped"] {
            let cause = causes_with(graph, node, &format!("{WATER_PREFIX}.{code}"))[0];
            let Origin::Derived { from } = &cause.origin else {
                panic!("{}: {code} is derived", name(r, placement));
            };
            assert!(
                from.contains(&limited_id),
                "{}: {code} lacks limited",
                name(r, placement)
            );
        }
        // A regression net: the published rows and the summary node are one
        // code path (the system's `band_mean`, every band and step equally
        // weighted).
        let rows = water.value();
        let mean = (0..ZONAL_BANDS)
            .flat_map(|b| (0..SEASON_STEPS).map(move |s| (b, s)))
            .map(|(b, s)| rows.available(b, s).0)
            .sum::<f64>()
            / (ZONAL_BANDS * SEASON_STEPS) as f64;
        let (node_mean, _) = number(available);
        assert!(
            (mean - node_mean).abs() <= 1e-12 * node_mean.abs().max(1.0),
            "{}: published rows {mean}, node {node_mean}",
            name(r, placement)
        );
        let light = causes_with(graph, node, &format!("{WATER_PREFIX}.surface-light"))[0];
        let Origin::Derived { from: light_from } = &light.origin else {
            panic!("{}: the surface light is derived", name(r, placement));
        };
        assert!(
            light_from.contains(&zonal.ice_sheet_edge.node())
                && !light_from.contains(&surface.climate.bond_albedo.node()),
            "{}: surface light causes {light_from:?}",
            name(r, placement)
        );
        checked += 1;
    }
    assert!(checked > 0, "no reference planet has a water cycle");
}

/// The number a node holds, with its unit.
fn number(node: &Node) -> (f64, &str) {
    match &node.value {
        NodeValue::Number { value, unit } => (*value, unit),
        other => panic!("{node:?} holds {other:?}"),
    }
}

/// A regression net on the water cycle of the earth-like reference
/// planet, printed beside Earth's values. The annual mean energy-flux
/// equator is printed and compared with nothing: Donohoe et al. 2013's
/// 5.3 deg S to 7.2 deg N is the seasonal range of the zonal ITCZ, not an
/// annual mean (no assertion anywhere; a departure, #854). Its cap does
/// not bind (the `capped` node is false), as on Earth; a sidereal
/// spin faster than Earth's clamps the Hadley edge's rotation input, and
/// a slower one does not.
fn the_earth_like_water_cycle() {
    let earth_like = ArchetypeId(Code::of("earth-like"));
    let (r, placement, state, graph) = planets()
        .find(|(_, _, p, _, _)| p.trial.archetype.as_ref() == Some(&earth_like))
        .map(|(_, r, p, state, graph)| (r, p, state, graph))
        .expect("the reference asks an earth-like");
    let zonal = zonal(state).expect("an earth-like has a surface");
    let water = zonal.water.as_ref().expect("an earth-like has a sea");
    let node = graph_node(graph, water.node());
    let cause = |code: &str| {
        let found = causes_with(graph, node, &format!("{WATER_PREFIX}.{code}"));
        assert_eq!(found.len(), 1, "{code}");
        found[0]
    };
    let efficiency = number(cause("efficiency")).0;
    let available = number(cause("available")).0;
    let light = number(cause("surface-light")).0;
    let capped = match &cause("capped").value {
        NodeValue::Flag(capped) => *capped,
        other => panic!("the cap holds {other:?}"),
    };
    let limited = number(cause("limited")).0;
    // The limit binds on Earth's mid-latitude summers (study 51 § 6.2).
    assert!(limited > 0.0, "the limit never bound");
    let hadley_node = cause("hadley-edge");
    let (hadley, _) = number(hadley_node);
    let flux_equator = number(cause("flux-equator")).0;
    let clamps: Vec<String> = causes_with(
        graph,
        hadley_node,
        &format!("{WATER_PREFIX}.hadley-edge.clamped"),
    )
    .iter()
    .map(|c| match &c.value {
        NodeValue::Code(code) => code.as_str().to_owned(),
        other => panic!("a clamp holds {other:?}"),
    })
    .collect();
    let ocean = state.surface.as_ref().unwrap().water.ocean_share.unwrap();
    let ocean = ocean.value().get();
    let profile = zonal.profile.value();
    let water = water.value();
    let steps = (ZONAL_BANDS * SEASON_STEPS) as f64;
    let (mut latent, mut evaporation) = (0.0, 0.0);
    for band in 0..ZONAL_BANDS {
        for step in 0..SEASON_STEPS {
            let t = (1.0 - ocean) * profile.land(band, step).0 + ocean * profile.sea(band, step).0;
            let e = water.evaporation(band, step).0;
            latent += latent_heat(Kelvin(t)) * e / steps;
            evaporation += e / steps;
        }
    }
    println!(
        "{}: efficiency {efficiency:.3}, available {available:.2} W m-2, \
         limited {limited} band-steps, L<E> {latent:.2} W m-2 ({:.2} mm/day), surface light {light:.4} \
         (capped: {capped}), Hadley edge {hadley:.2} deg \
         (clamped: {clamps:?}), annual mean flux equator {flux_equator:.2} deg",
        name(r, placement),
        evaporation * DAY.0,
    );
    assert!(!capped, "the cap binds at a surface light of {light}");
    let spin = Second::from(*state.spin.rotation_period.value()).0;
    let earth_spin = TAU / EARTH_ANGULAR_VELOCITY;
    assert_eq!(
        clamps.iter().any(|c| c == "rotation"),
        spin < earth_spin,
        "a {spin} s spin against Earth's {earth_spin} s: clamps {clamps:?}"
    );
}

/// A body at a date (#1526), on reference 7 and clones of its draw (no
/// draw of its own): a planet's keyframe is computed once and then served
/// by the cache (`draw` is not called again), the star's is computed and
/// never cached, a drawn seed stores nothing, and a moon, a missing body
/// or a date outside the star's life leave no keyframe file. Then
/// `map-generator system --body --date` prints and cuts it (one draw of
/// its own: the command draws).
fn a_body_at_a_date() {
    let r = &references()[EARTH_LIKE_REFERENCE];
    let date = marked_date(r);
    let calls = std::cell::Cell::new(0);
    let draw = |_: &Inputs| {
        calls.set(calls.get() + 1);
        Ok::<_, SystemError>(Generated {
            drawn: r.drawn.clone(),
            trace: r.trace.clone(),
            timelines: r.timelines.clone(),
        })
    };
    let store = |root: &tempfile::TempDir| {
        adapters::FsStore::new(root.path().to_path_buf(), catalogue::DEFAULT_BUDGET)
    };
    let root = tempfile::tempdir().unwrap();
    let first = adapters::body_at(&store(&root), &r.inputs, "b", date, true, draw).unwrap();
    let second = adapters::body_at(&store(&root), &r.inputs, "b", date, true, draw).unwrap();
    assert_eq!(calls.get(), 1, "a_body_at_a_date: the second call is a hit");
    assert_eq!(first, second, "a_body_at_a_date");
    assert_eq!(first.2.date(), date, "a_body_at_a_date");
    assert_eq!(keyframe_files(root.path()), 1, "a_body_at_a_date");
    // The star's keyframe is cached like a planet's: the first call
    // computes it (one more draw), the second is a hit.
    let (_, designation, keyframe) =
        adapters::body_at(&store(&root), &r.inputs, "A", date, true, draw).unwrap();
    assert_eq!(designation.body, BodyPath::Star, "a_body_at_a_date");
    assert_eq!(keyframe.date(), date, "a_body_at_a_date");
    assert_eq!(calls.get(), 2, "a_body_at_a_date: the star is computed");
    assert_eq!(keyframe_files(root.path()), 2, "a_body_at_a_date");
    let again = adapters::body_at(&store(&root), &r.inputs, "A", date, true, draw).unwrap();
    assert_eq!(
        calls.get(),
        2,
        "a_body_at_a_date: the star's second call is a hit"
    );
    assert_eq!(again.2, keyframe, "a_body_at_a_date");
    // Refusals leave no new file.
    for body in ["b I", "z"] {
        let refused =
            adapters::body_at(&store(&root), &r.inputs, body, date, true, draw).unwrap_err();
        assert!(
            matches!(
                refused,
                adapters::BodyAtError::System(SystemError::NotAPlanet { .. })
            ),
            "a_body_at_a_date: {body}: {refused}"
        );
    }
    for outside in [Gyr(-1.0), Gyr(1e3)] {
        let refused =
            adapters::body_at(&store(&root), &r.inputs, "b", outside, true, draw).unwrap_err();
        assert!(
            matches!(
                refused,
                adapters::BodyAtError::System(SystemError::Stellar(_))
            ),
            "a_body_at_a_date: {outside:?}: {refused}"
        );
    }
    assert_eq!(keyframe_files(root.path()), 2, "a_body_at_a_date");
    // A drawn seed (keep = false) stores nothing.
    let drawn_root = tempfile::tempdir().unwrap();
    adapters::body_at(&store(&drawn_root), &r.inputs, "A", date, false, draw).unwrap();
    assert!(
        files_under(drawn_root.path()).is_empty(),
        "a_body_at_a_date: a drawn seed stored a file"
    );
    // The command, with reference 7's own flags.
    let (root, cuts) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let date_text = date.0.to_string();
    let argv = [
        "map-generator",
        "system",
        "--seed",
        "7",
        "--metallicity",
        "0",
        "--archetype",
        "earth-like=1",
        "--root",
        root.path().to_str().unwrap(),
        "--body",
        "b",
        "--date",
        &date_text,
        "--cross-sections",
        cuts.path().to_str().unwrap(),
    ];
    let run = map_generator::dispatch(
        &<map_generator::args::Cli as clap::Parser>::try_parse_from(argv).unwrap(),
    );
    let printed: Keyframe = serde_json::from_str(&run.output.unwrap()).unwrap();
    assert_eq!(printed.date(), date, "a_body_at_a_date: the command");
    let cut = files_under(cuts.path());
    assert_eq!(cut.len(), 1, "a_body_at_a_date: the command's cut");
    let name = cut[0].file_name().unwrap().to_str().unwrap();
    assert!(name.contains("-b-"), "a_body_at_a_date: {name:?}");
    assert_eq!(
        keyframe_files(root.path()),
        1,
        "a_body_at_a_date: the command"
    );
}
