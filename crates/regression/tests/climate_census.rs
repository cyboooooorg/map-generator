//! The census of the coast factor `w / <w>` on 15 km worlds of the
//! reference planets (tier 3): the map's coast weighting has no cap
//! (study 43; `docs/science/surface-temperature.md`, "Where it departs
//! from the science"), so a band with little land can give a large
//! factor to a few cells. This prints, per band, the largest factor of
//! each planet's land and the area-weighted mean (which must be 1).

use regression::references;
use science::constants::{DAY, JULIAN_YEAR_DAYS, ZERO_CELSIUS};
use science::energy_balance::moisture::{evaporation_efficiency, evaporation_limit, latent_heat};
use science::surface::{Material, SnowStep, Sublimation, ice_reach, snow_year, summer_warmth};
use science::units::{Day, Kelvin, Metre, Pascal, Second};
use system::ArchetypeId;
use timeline::{BodyState, Code, IceEdge, Renewal, SEASON_STEPS, Timeline, ZONAL_BANDS};
use world::Grid;
use world::Values;
use world::climate::{
    BAND_WIDTH, Forcing, band_of, band_value, coast_factors, halves, koppen, precipitation,
    precipitation_fields, sea_distance, seasons, steps, wetness,
};
use world::eroded_relief;
use world::surface::{self, LIQUID, MATERIAL, VEGETATION};

/// Definition: the census grid's cell size, 15 km, the heavy tier's
/// world resolution.
const CELL: Metre = Metre(15e3);

#[test]
#[ignore = "heavy: generates the 15 km reliefs of the reference planets"]
fn the_coast_factor_census() {
    let mut worst = (0.0_f64, String::new(), 0);
    for reference in references() {
        for timeline in reference.planet_timelines() {
            let BodyState::Planet(state) = timeline.keyframes[0].state() else {
                continue;
            };
            if state.surface.is_none() {
                continue;
            }
            let radius = Metre::from(*state.bulk.radius.value());
            let grid = Grid::for_radius(radius, CELL);
            let relief = eroded_relief(state, timeline.seed, &grid).unwrap();
            let Values::U8(sea) = &relief.sea.values else {
                panic!("the sea mask is u8")
            };
            let factors = coast_factors(&grid, sea, &sea_distance(&grid, radius, sea));
            let mut maxima = [0.0_f64; ZONAL_BANDS];
            let mut sums = [(0.0_f64, 0.0_f64); ZONAL_BANDS];
            for k in (0..grid.cell_count()).filter(|&k| sea[k] == 0) {
                let band = band_of(grid.point(k)[2]);
                maxima[band] = maxima[band].max(factors[k]);
                sums[band].0 += grid.area(k) * factors[k];
                sums[band].1 += grid.area(k);
            }
            let land: f64 = sums.iter().map(|s| s.1).sum();
            let dry = sea.iter().all(|&s| s == 0);
            println!(
                "{} (seed {}): {} cells of {} km, land {:.3} of the sphere",
                timeline.body,
                reference.inputs.seed.get(),
                grid.cell_count(),
                CELL.0 / 1e3,
                land / (4.0 * std::f64::consts::PI)
            );
            if dry {
                println!("  no sea: every factor is 1");
                continue;
            }
            for band in 0..ZONAL_BANDS {
                if sums[band].1 == 0.0 {
                    continue;
                }
                let mean = sums[band].0 / sums[band].1;
                assert!(
                    (mean - 1.0).abs() < 1e-9,
                    "{}: band {band} averages {mean}",
                    timeline.body
                );
                println!(
                    "  band {band:2} (x from {:+.3}): largest w/<w> {:.3}, mean {mean:.6}",
                    -1.0 + band as f64 * BAND_WIDTH,
                    maxima[band]
                );
                if maxima[band] > worst.0 {
                    worst = (maxima[band], timeline.body.to_string(), band);
                }
            }
        }
    }
    println!(
        "the largest w/<w> of all: {:.3}, {} band {}",
        worst.0, worst.1, worst.2
    );
    assert!(worst.0.is_finite(), "a coast factor is not finite");
}

/// Source: Adler et al. 2018, Table 1 (GPCP, global, mm/day): 2.25 over
/// land and 2.89 over ocean.
const ADLER_GLOBAL: (f64, f64) = (2.25, 2.89);
/// Source: Adler et al. 2018, Table 4 (p. 6), GPCP, 40 degrees S to 40
/// degrees N, mm/day: 2.81 over land and 3.00 over ocean.
const ADLER_TROPICS: (f64, f64) = (2.81, 3.00);
/// Source: Earth's land mean over the ocean mean at the land's own
/// latitudes (per 2.5 degree row, the ocean row mean weighted by the
/// row's land area, rows without ocean excluded), 90 degrees S to 90
/// degrees N and 40 degrees S to 40 degrees N: derived from GPCP v2.3
/// monthly precipitation 1991-2020 with the NOAA OISST land-sea mask,
/// Wiki study 44, § 11 (the decision is recorded in issue #869).
const EARTH_EQUAL_LATITUDE: (f64, f64) = (0.783, 0.916);
/// Source: ICOADS Release 3 (Freeman et al. 2017), 2005–2014, the ocean's
/// latent heat flux (`lflx`), W m⁻², annual band means of bands 5
/// (44° S) to 33 (59° N), Wiki study 51 § 6.1 and its appendix "the zonal
/// check of § 6.1, reproducible" (the column study 53 compares against).
const ICOADS_LATENT: [f64; 29] = [
    71.5, 88.9, 110.8, 118.9, 128.2, 137.4, 144.9, 156.9, 153.3, 146.3, 136.8, 130.1, 113.6, 117.5,
    122.3, 133.9, 144.1, 148.8, 152.3, 148.5, 139.9, 131.4, 123.3, 113.5, 95.4, 64.1, 51.8, 46.3,
    48.4,
];

/// Definition: the band of `ICOADS_LATENT[0]`.
const ICOADS_FIRST_BAND: usize = 5;

/// Source: the equator band and the subtropical band of the ICOADS
/// comparison, bands 18 and 23, and ICOADS's ratio of their latent heat
/// flux, 0.77 (`ICOADS_LATENT[13] / ICOADS_LATENT[18]`, Wiki study 51
/// § 6.1).
const EQUATOR_SUBTROPICS: (usize, usize, f64) = (18, 23, 0.77);

/// Definition: `sin 40 degrees`, the edge of the tropics' belt in
/// `x = sin φ`.
const TROPICS_X: f64 = 0.642_787_609_686_539_3;

/// The band's zonal mean temperature at step `s`, K: land and sea mixed
/// by the ocean share, `T̄ = f_L T_L + f_W T_W` (NCC81 eq. 56), the
/// temperature the engine's water cycle reads.
fn band_mean(forcing: &Forcing, ocean: f64, b: usize, s: usize) -> f64 {
    (1.0 - ocean) * forcing.profile.land(b, s).0 + ocean * forcing.profile.sea(b, s).0
}

#[test]
#[ignore = "heavy: generates the 15 km worlds of the reference planets"]
fn the_precipitation_census() {
    for reference in references() {
        for timeline in reference.planet_timelines() {
            let BodyState::Planet(state) = timeline.keyframes[0].state() else {
                continue;
            };
            if state.surface.is_none() {
                continue;
            }
            let radius = Metre::from(*state.bulk.radius.value());
            let grid = Grid::for_radius(radius, CELL);
            let relief = eroded_relief(state, timeline.seed, &grid).unwrap();
            let (Values::F32(height), Values::U8(sea)) =
                (&relief.height.values, &relief.sea.values)
            else {
                panic!("the height is f32 and the sea mask u8")
            };
            let name = format!("{} (seed {})", timeline.body, reference.inputs.seed.get());
            let Ok(forcing) = Forcing::read(state) else {
                println!("{name}: no zonal climate, skipped");
                continue;
            };
            let Some(rain) = precipitation(
                &forcing,
                &grid,
                radius,
                height,
                sea,
                &sea_distance(&grid, radius, sea),
            ) else {
                println!("{name}: no water cycle, skipped");
                continue;
            };
            let water = forcing.water.as_ref().unwrap();
            // The annual mean latent heat flux L E, W m⁻² (ICOADS's lflx
            // is one), with L at the band's mean temperature.
            let ocean = state.surface.as_ref().unwrap().water.ocean_share;
            let ocean = ocean.map_or(0.0, |share| share.value().get());
            let annual: Vec<f64> = (0..ZONAL_BANDS)
                .map(|b| {
                    (0..SEASON_STEPS)
                        .map(|s| {
                            latent_heat(Kelvin(band_mean(&forcing, ocean, b, s)))
                                * water.evaporation(b, s).0
                        })
                        .sum::<f64>()
                        / SEASON_STEPS as f64
                })
                .collect();
            let bands = ICOADS_FIRST_BAND..ICOADS_FIRST_BAND + ICOADS_LATENT.len();
            let mean_of = |values: &mut dyn Iterator<Item = f64>| {
                let (sum, n) = values.fold((0.0, 0usize), |(s, n), v| (s + v, n + 1));
                sum / n as f64
            };
            let model_mean = mean_of(&mut bands.clone().map(|b| annual[b]));
            let icoads_mean = mean_of(&mut ICOADS_LATENT.iter().copied());
            let rms = mean_of(
                &mut bands
                    .clone()
                    .zip(ICOADS_LATENT)
                    .map(|(b, o)| (annual[b] / model_mean - o / icoads_mean).powi(2)),
            )
            .sqrt();
            let (equator, subtropics, observed) = EQUATOR_SUBTROPICS;
            println!(
                "{name}: L E over its mean, bands 5-33: model {:.2?}",
                bands
                    .clone()
                    .map(|b| annual[b] / model_mean)
                    .collect::<Vec<_>>()
            );
            println!(
                "  ICOADS {:.2?}",
                ICOADS_LATENT
                    .iter()
                    .map(|o| o / icoads_mean)
                    .collect::<Vec<_>>()
            );
            println!(
                "  L E vs ICOADS: shape RMS {rms:.3}, L E(band {equator}) / L E(band {subtropics}) {:.3} (ICOADS {observed})",
                annual[equator] / annual[subtropics]
            );
            let cells = grid.cell_count();
            let bands: Vec<usize> = (0..cells).map(|k| band_of(grid.point(k)[2])).collect();
            // Area sums by band and step, then by band and land or sea.
            let mut area = [0.0_f64; ZONAL_BANDS];
            let mut sums = [[0.0_f64; SEASON_STEPS]; ZONAL_BANDS];
            // [band][is_sea] -> (area, rain integrated over the year)
            let mut kinds = [[(0.0_f64, 0.0_f64); 2]; ZONAL_BANDS];
            // The same two kinds, for the tropics' belt.
            let mut tropics = [(0.0_f64, 0.0_f64); 2];
            for k in 0..cells {
                let (b, a) = (bands[k], grid.area(k));
                let kind = usize::from(sea[k] == 1);
                area[b] += a;
                let mut year = 0.0_f64;
                for (s, sum) in sums[b].iter_mut().enumerate() {
                    let flux = f64::from(rain.at(s, k));
                    assert!(
                        flux.is_finite() && flux >= 0.0,
                        "{name}: cell {k} step {s} has {flux}"
                    );
                    *sum += a * flux;
                    year += flux;
                }
                let year = year / SEASON_STEPS as f64;
                kinds[b][kind].0 += a;
                kinds[b][kind].1 += a * year;
                if grid.point(k)[2].abs() <= TROPICS_X {
                    tropics[kind].0 += a;
                    tropics[kind].1 += a * year;
                }
            }
            for b in 0..ZONAL_BANDS {
                if area[b] == 0.0 {
                    continue;
                }
                for (s, sum) in sums[b].iter().enumerate() {
                    let mean = sum / area[b];
                    let target = water.precipitation(b, s).0;
                    let tolerance = if target == 0.0 { 1e-15 } else { 1e-6 * target };
                    assert!(
                        (mean - target).abs() <= tolerance,
                        "{name}: band {b} step {s} averages {mean}, the engine says {target}"
                    );
                }
            }
            let (_, clamped) = precipitation_fields(&wetness(&rain));
            let land = kinds
                .iter()
                .map(|k| k[0])
                .fold((0.0, 0.0), |a, c| (a.0 + c.0, a.1 + c.1));
            let ocean = kinds
                .iter()
                .map(|k| k[1])
                .fold((0.0, 0.0), |a, c| (a.0 + c.0, a.1 + c.1));
            println!(
                "{name}: {cells} cells of {} km, land {:.3} of the sphere, {clamped} cells clamped",
                CELL.0 / 1e3,
                land.0 / (4.0 * std::f64::consts::PI)
            );
            let mean = |t: (f64, f64)| {
                if t.0 > 0.0 {
                    t.1 / t.0 * 86_400.0
                } else {
                    f64::NAN
                }
            };
            for b in 0..ZONAL_BANDS {
                if area[b] == 0.0 {
                    continue;
                }
                println!(
                    "  band {b:2} (x from {:+.3}): land {:7.3} mm/day, sea {:7.3} mm/day",
                    -1.0 + b as f64 * BAND_WIDTH,
                    mean(kinds[b][0]),
                    mean(kinds[b][1])
                );
            }
            if land.0 == 0.0 || ocean.0 == 0.0 {
                println!("  no land or no sea: the ratios are skipped");
                continue;
            }
            let global = mean(land) / mean(ocean);
            let belt = mean(tropics[0]) / mean(tropics[1]);
            // The equal-latitude ratios: per band with land and sea, the
            // land mean over the sea mean, weighted by the band's land
            // area. The tropics' belt takes the bands centred within it.
            let equal = |belt_only: bool| {
                let (mut over, mut under) = (0.0, 0.0);
                for (b, kind) in kinds.iter().enumerate() {
                    let centre = -1.0 + (b as f64 + 0.5) * BAND_WIDTH;
                    if kind[0].0 == 0.0
                        || kind[1].0 == 0.0
                        || (belt_only && centre.abs() > TROPICS_X)
                    {
                        continue;
                    }
                    over += kind[0].1;
                    under += kind[0].0 * mean(kind[1]) / 86_400.0;
                }
                over / under
            };
            let (equal_global, equal_belt) = (equal(false), equal(true));
            println!(
                "  land/sea, equal latitude: global {equal_global:.3} (Earth {:.3}), 40S-40N {equal_belt:.3} (Earth {:.3})",
                EARTH_EQUAL_LATITUDE.0, EARTH_EQUAL_LATITUDE.1
            );
            println!(
                "  land/sea, raw: global {global:.3} (Adler {:.3}), 40S-40N {belt:.3} (Adler {:.3})",
                ADLER_GLOBAL.0 / ADLER_GLOBAL.1,
                ADLER_TROPICS.0 / ADLER_TROPICS.1
            );
            assert!(
                equal_global < 1.0,
                "{name}: land rains as much as the sea at equal latitude ({equal_global})"
            );
            assert!(
                equal_belt < 1.0,
                "{name}: the tropics' land rains as much as the sea at equal latitude ({equal_belt})"
            );
        }
    }
}

/// Source: the area share of the land in the Köppen-Geiger groups A, B,
/// C, D and E, per cent, 1991-2020, computed by the project from the 0.1
/// degree map of Beck et al. (2023), `koppen_geiger_tif.zip`
/// (figshare, 10.6084/m9.figshare.21789074), with cos(latitude) cell
/// weights; `docs/science/climate-classes.md` records the computation.
const BECK_1991_2020: [f64; 5] = [20.7, 28.5, 12.3, 24.1, 14.4];

/// Source: the same computation as [`BECK_1991_2020`] without the cells
/// south of 60 degrees S (Antarctica); see
/// `docs/science/climate-classes.md`.
const BECK_1991_2020_NO_ANTARCTICA: [f64; 5] = [22.5, 31.1, 13.4, 26.3, 6.7];

/// Prints the census next to Beck et al.'s shares; it does not gate on them.
#[test]
#[ignore = "heavy: generates the 15 km earth-like worlds"]
fn the_koppen_census() {
    let earth_like = ArchetypeId(Code::of("earth-like"));
    let mut classed = 0;
    for reference in references() {
        for (placement, timeline) in reference
            .drawn
            .placements
            .iter()
            .zip(&reference.timelines[1..])
        {
            if placement.trial.archetype.as_ref() != Some(&earth_like) {
                continue;
            }
            let BodyState::Planet(state) = timeline.keyframes[0].state() else {
                continue;
            };
            let name = format!("{} (seed {})", timeline.body, reference.inputs.seed.get());
            let Ok(forcing) = Forcing::read(state) else {
                println!("{name}: no zonal climate, skipped");
                continue;
            };
            let radius = Metre::from(*state.bulk.radius.value());
            let grid = Grid::for_radius(radius, CELL);
            let relief = eroded_relief(state, timeline.seed, &grid).unwrap();
            let (Values::F32(height), Values::U8(sea)) =
                (&relief.height.values, &relief.sea.values)
            else {
                panic!("the height is f32 and the sea mask u8")
            };
            let distance = sea_distance(&grid, radius, sea);
            let Some(rain) = precipitation(&forcing, &grid, radius, height, sea, &distance) else {
                println!("{name}: no water cycle, skipped");
                continue;
            };
            let map = steps(&forcing, &grid, height, sea, &distance);
            let seasons = seasons(&map, *state.year.value()).unwrap();
            let (_, field) = koppen(
                &seasons,
                &wetness(&rain),
                &halves(&rain, &seasons.summer),
                sea,
            );
            let Values::U8(class) = &field.values else {
                panic!("the class is u8")
            };
            // A, B, C, D, E by area.
            let mut share = [0.0_f64; 5];
            for (k, &code) in class.iter().enumerate() {
                let group = match code {
                    0 => continue,
                    1..=3 => 0,
                    4..=7 => 1,
                    8..=16 => 2,
                    17..=28 => 3,
                    29..=30 => 4,
                    _ => panic!("{name}: cell {k} has class {code}"),
                };
                share[group] += grid.area(k);
            }
            let land: f64 = share.iter().sum();
            if land == 0.0 {
                println!("{name}: no land, skipped");
                continue;
            }
            share.iter_mut().for_each(|s| *s /= land);
            assert!((share.iter().sum::<f64>() - 1.0).abs() < 1e-9);
            let row = |label: &str, v: [f64; 5]| {
                println!(
                    "  {label:<24} A {:5.1}  B {:5.1}  C {:5.1}  D {:5.1}  E {:5.1}",
                    v[0], v[1], v[2], v[3], v[4]
                )
            };
            println!(
                "{name}: land {:.3} of the sphere",
                land / (4.0 * std::f64::consts::PI)
            );
            row("this world, % of land", share.map(|s| s * 100.0));
            row("Beck 1991-2020", BECK_1991_2020);
            row("Beck, no Antarctica", BECK_1991_2020_NO_ANTARCTICA);
            classed += 1;
        }
    }
    assert!(classed > 0, "no earth-like world was classed");
}

/// Source: the share of the land under perennial ice, 12.5 % (Bamber et
/// al. 2018, as cited on a Cambridge Core page); `docs/science/surface-layers.md`,
/// "The Earth check".
const EARTH_ICE_SHARE: f64 = 0.125;
/// Source: the Northern Hemisphere snow extent in late December to
/// January, 46.6 million km^2 (Robinson 1993, Annals of Glaciology
/// 17); `docs/science/surface-layers.md`, "The Earth check".
const EARTH_JANUARY_SNOW_MKM2: f64 = 46.6;
/// Source: the vegetated share of the dry ground on Earth, for land with
/// a summer warmth index above 35 and at most 35 (study 50, § 7), as
/// `(high, low)`: 0.786 is the cells with SWI > 35 and crops at most 20 %,
/// 0.736 all the cells with SWI <= 35; `docs/science/surface-layers.md`, "The Earth check".
const EARTH_VEGETATED: (f64, f64) = (0.786, 0.736);
/// Source: the closed (endorheic) basins cover a fifth of the Earth's land
/// surface, 32.67 million km^2 (Wang et al. 2018, Nature Geoscience 11,
/// 926); `docs/science/surface-layers.md`, "The Earth check".
const EARTH_ENDORHEIC_SHARE: f64 = 0.2;
/// Source: the natural lakes of 10 ha and more cover 2.67 million km^2,
/// 1.8 % of the global land area (Messager et al. 2016, Nature
/// Communications 7, 13603, abstract: HydroLAKES);
/// `docs/science/rivers-and-lakes.md`, "Where a lake stands".
const EARTH_LAKE_SHARE: f64 = 0.018;
/// Source: Earth's available energy for the PET, 0.578 (the engine's
/// `AVAILABLE_SHARE` since #1229; 0.579 and 139.9 before) of the global
/// mean sunlight absorbed at the top of the atmosphere, 241.6 W m^-2 over 2001-2024 (CERES EBAF-TOA
/// Ed4.2.1, Loeb et al. 2018), W m^-2: the `A` of study 50's fit (§ 4.2);
/// `docs/science/surface-layers.md`, "Plants against drought".
const EARTH_AVAILABLE: f64 = 139.6;
/// Definition: the step that ends first after the northern winter
/// solstice, counting 12 steps from the northern spring equinox (step 9
/// ends about 10/12 of a year after March, in January).
const MIDWINTER_STEP: usize = 9;

/// Prints the surface layers of the earth-like worlds next to Earth's
/// values; it does not gate on them. The endorheic share counts only the
/// catchments of the basins that hold their water (`surface::lakes`, the
/// rule of the salt); the depressions that overflow are printed apart.
/// The references are `Lifeless`, so
/// the vegetation is laid as if their biosphere were `Modern`.
#[test]
#[ignore = "heavy: generates the 15 km earth-like worlds"]
fn the_surface_census() {
    let earth_like = ArchetypeId(Code::of("earth-like"));
    let mut done = 0;
    for reference in references() {
        for (placement, timeline) in reference
            .drawn
            .placements
            .iter()
            .zip(&reference.timelines[1..])
        {
            if placement.trial.archetype.as_ref() != Some(&earth_like) {
                continue;
            }
            let BodyState::Planet(state) = timeline.keyframes[0].state() else {
                continue;
            };
            let name = format!("{} (seed {})", timeline.body, reference.inputs.seed.get());
            let (Ok(climate), Ok(mut forcing)) =
                (Forcing::read(state), surface::Forcing::read(state))
            else {
                println!("{name}: no surface layers, skipped");
                continue;
            };
            forcing.plants = true;
            let radius = Metre::from(*state.bulk.radius.value());
            let grid = Grid::for_radius(radius, CELL);
            let relief = eroded_relief(state, timeline.seed, &grid).unwrap();
            let (Values::F32(height), Values::U8(sea)) =
                (&relief.height.values, &relief.sea.values)
            else {
                panic!("the height is f32 and the sea mask u8")
            };
            let distance = sea_distance(&grid, radius, sea);
            let Some(rain) = precipitation(&climate, &grid, radius, height, sea, &distance) else {
                println!("{name}: no water cycle, skipped");
                continue;
            };
            let map = steps(&climate, &grid, height, sea, &distance);
            let layers = surface::layers(
                &forcing,
                &climate,
                &grid,
                radius,
                &map,
                Some(&rain),
                height,
                sea,
                &relief.cones,
            )
            .unwrap();
            let field = |code: &'static str| {
                let (_, f) = layers
                    .fields
                    .iter()
                    .find(|(id, _)| id.0 == Code::of(code))
                    .unwrap();
                f.values.clone()
            };
            let (Values::U8(material), Values::F32(cover), Values::U8(liquid)) =
                (field(MATERIAL), field(VEGETATION), field(LIQUID))
            else {
                panic!("the material and the liquid are u8 and the vegetation f32")
            };
            let window = Day(forcing.year.0.max(JULIAN_YEAR_DAYS));
            let days = Day(forcing.year.0 / SEASON_STEPS as f64);
            let seconds = Second::from(days).0;
            let km2 = radius.0 * radius.0 / 1e6;
            let (mut land, mut ice, mut snow) = (0.0, 0.0, 0.0);
            let (mut salt, mut closed, mut depressions, mut lakes) = (0.0, 0.0, 0.0, 0.0);
            let mut regolith = 0.0;
            // (area, area-weighted cover) of the dry ground above and
            // at or below SWI 35.
            let (mut warm, mut cold) = ((0.0, 0.0), (0.0, 0.0));
            // Area-weighted land steps where the bulk limit is under
            // `η A / L`: where it caps the PET.
            let water = climate.water.as_ref().unwrap();
            let rows: Vec<[f64; ZONAL_BANDS]> = (0..SEASON_STEPS)
                .map(|s| std::array::from_fn(|b| water.available(b, s).0))
                .collect();
            let (pressure, air) = (
                Pascal::from(climate.pressure),
                climate.air.partial_pressures(),
            );
            let sublimation = Sublimation::new(pressure, &air, climate.gravity);
            let mut capped = 0.0;
            for k in (0..grid.cell_count()).filter(|&k| sea[k] == 0) {
                let a = grid.area(k);
                land += a;
                for (s, row) in rows.iter().enumerate() {
                    let t = Kelvin(f64::from(map.at(s, k)));
                    let available = band_value(row, grid.point(k)[2]).max(0.0);
                    if let (Some(eta), Some(limit)) = (
                        evaporation_efficiency(t, pressure, &air),
                        evaporation_limit(t, pressure, &air),
                    ) && limit.0 < eta * available / latent_heat(t)
                    {
                        capped += a / SEASON_STEPS as f64;
                    }
                }
                let celsius: Vec<f64> = (0..SEASON_STEPS)
                    .map(|s| f64::from(map.at(s, k)) - ZERO_CELSIUS)
                    .collect();
                let year: Vec<SnowStep> = (0..SEASON_STEPS)
                    .map(|s| SnowStep {
                        celsius: celsius[s],
                        precipitation_mm: f64::from(rain.at(s, k)) * seconds,
                        sublimation_mm: sublimation.step_mm(celsius[s], days),
                        days,
                    })
                    .collect();
                if grid.point(k)[2] > 0.0 && snow_year(&year, window).pack_end[MIDWINTER_STEP] > 0.0
                {
                    snow += a;
                }
                if liquid[k] != 0 {
                    lakes += a;
                }
                match material[k] {
                    m if m == surface::material_code(Material::Ice) => ice += a,
                    m if m == surface::material_code(Material::Salt) => salt += a,
                    m if m == surface::material_code(Material::Regolith) => regolith += a,
                    _ => {}
                }
                if material[k] != surface::material_code(Material::Ice)
                    && material[k] != surface::material_code(Material::Salt)
                {
                    let bin = if summer_warmth(&celsius, window) > 35.0 {
                        &mut warm
                    } else {
                        &mut cold
                    };
                    bin.0 += a;
                    bin.1 += a * f64::from(cover[k]);
                }
            }
            // Every depression keeping what reaches it: the area that drains
            // into one, overflowing or not.
            if let Some(drainage) = surface::Drainage::new(&grid, height, sea) {
                let cells: Vec<[f64; 1]> = (0..grid.cell_count()).map(|k| [grid.area(k)]).collect();
                let through = drainage.accumulate(&cells, |_, _, _| true);
                depressions += drainage
                    .floors()
                    .iter()
                    .flatten()
                    .map(|&k| through[k][0])
                    .sum::<f64>();
            }
            for (k, _) in layers.closed_catchment.iter().enumerate().filter(|c| *c.1) {
                closed += grid.area(k);
            }
            if land == 0.0 {
                println!("{name}: no land, skipped");
                continue;
            }
            println!(
                "{name}: land {:.3} of the sphere, radius {:.0} km, {:.1} million km^2 of land",
                land / (4.0 * std::f64::consts::PI),
                radius.0 / 1e3,
                land * km2 / 1e6
            );
            println!(
                "  perennial ice, share of land: {:.1} % (Earth {:.1} %)",
                ice / land * 100.0,
                EARTH_ICE_SHARE * 100.0
            );
            println!(
                "  northern midwinter snow extent (end of step {MIDWINTER_STEP}): {:.1} million km^2 (Earth {EARTH_JANUARY_SNOW_MKM2})",
                snow * km2 / 1e6
            );
            let mean = |t: (f64, f64)| if t.0 > 0.0 { t.1 / t.0 } else { f64::NAN };
            println!(
                "  mean cover of the dry ground, SWI > 35: {:.3} (Earth {}), SWI <= 35: {:.3} (Earth {})",
                mean(warm),
                EARTH_VEGETATED.0,
                mean(cold),
                EARTH_VEGETATED.1
            );
            println!(
                "  closed basins' catchment (water not reaching the sea), share of land: {:.1} % (Earth {:.0} %)",
                closed / land * 100.0,
                EARTH_ENDORHEIC_SHARE * 100.0
            );
            println!(
                "  all depressions' catchment, overflowing ones included, share of land: {:.1} %",
                depressions / land * 100.0
            );
            println!(
                "  lakes (liquid off the sea), share of land: {:.2} % (Earth {:.1} %)",
                lakes / land * 100.0,
                EARTH_LAKE_SHARE * 100.0
            );
            println!("  salt, share of land: {:.2} %", salt / land * 100.0);
            println!(
                "  regolith (land that never thaws, not ice), share of land: {:.1} %",
                regolith / land * 100.0
            );
            println!(
                "  land steps whose PET the bulk limit caps: {:.1} %",
                capped / land * 100.0
            );
            // The bands are equal in sin(latitude), so equal in area, and
            // the steps equal in length: the plain mean is the global one.
            let available: f64 = (0..ZONAL_BANDS)
                .flat_map(|b| (0..SEASON_STEPS).map(move |s| (b, s)))
                .map(|(b, s)| water.available(b, s).0)
                .sum::<f64>()
                / (ZONAL_BANDS * SEASON_STEPS) as f64;
            println!(
                "  global mean annual available energy A: {available:.1} W m^-2 (Earth {EARTH_AVAILABLE})"
            );
            done += 1;
        }
    }
    assert!(done > 0, "no earth-like world was laid");
}

/// Definition: the Mars-like seeds of the #979 oracle and of study 50
/// § 2.6, drawn as `map-generator system --seed N --archetype
/// mars-like=1` draws them.
const MARS_LIKE_SEEDS: std::ops::RangeInclusive<u64> = 1..=12;

/// Source: Jouzel & Merlivat 1984, as quoted by Fortuin & Oerlemans
/// 1990, Ann. Glaciol. 14, p. 80, Eq. 1: the temperature of the top of
/// the Antarctic inversion, `T_f = 0.67 T_s + 88.9 K`, whose saturation
/// pressure over ice "sets an upper limit to the amount of vapour
/// available for precipitation" (after Robin 1977).
const INVERSION: (f64, f64) = (0.67, 88.9);

/// Source: Stenni et al. 2016, The Cryosphere 10, 2415, § 1, p. 2418: Dome C,
/// "temperature at -10 m: -54.5 C; snow accumulation rate: ~25 mm w.e.
/// year-1" (K, mm a year).
const DOME_C: (f64, f64) = (218.65, 25.0);

/// Definition: the latitude of the mid-latitude check, 47.5°: the
/// census reads the band containing it (46.2-51.1°, bands equal in
/// sin(latitude)), study 50 § 2.6's mid-latitude band.
const MID_LATITUDE_DEG: f64 = 47.5;

/// Earth's cold-end accumulation at a surface temperature `t`, mm a
/// year: Dome C's, scaled by the ice saturation pressure at the
/// inversion's top (study 50 § 2.6, a check on Earth's air, not a law).
fn inversion_snowfall(t: f64) -> f64 {
    let top =
        |t: f64| science::water::sublimation_pressure(Kelvin(INVERSION.0 * t + INVERSION.1)).0;
    DOME_C.1 * top(t) / top(DOME_C.0)
}

/// The Mars-like planet of `seed`, drawn as `map-generator system --seed
/// N --archetype mars-like=1` draws it.
fn mars_like(seed: u64) -> Timeline {
    use std::collections::BTreeMap;
    use system::planet::Chain;
    use system::{INPUTS_SCHEMA, Inputs, Request, SystemRequest, generate_with};
    use timeline::Seed;

    let mars_like = ArchetypeId(Code::of("mars-like"));
    let inputs = Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(seed),
        present: None,
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: BTreeMap::from([(mars_like.clone(), 1)]),
        }),
    };
    let mut generated = generate_with(&inputs, Chain).unwrap();
    let rank = generated
        .drawn
        .placements
        .iter()
        .position(|p| p.trial.archetype.as_ref() == Some(&mars_like))
        .expect("the asked mars-like is placed");
    generated.timelines.swap_remove(rank + 1)
}

/// #992: the material of the Mars-like planets' land, per seed (study
/// 50 § 3.4): the shares of ice, soil, regolith, rock and salt.
/// Printed, not asserted; legacy-final gives no soil there (DustPlain and
/// RockyWaste 62-91 %, Mountain the rest).
#[test]
#[ignore = "heavy: generates the 15 km worlds of twelve Mars-like seeds"]
fn the_mars_like_material_census() {
    let mut done = 0;
    for seed in MARS_LIKE_SEEDS {
        let timeline = mars_like(seed);
        let BodyState::Planet(state) = timeline.keyframes[0].state() else {
            panic!("{}: not a planet", timeline.body)
        };
        let name = format!("{} (seed {seed})", timeline.body);
        let (Ok(climate), Ok(forcing)) = (Forcing::read(state), surface::Forcing::read(state))
        else {
            println!("{name}: no surface layers, skipped");
            continue;
        };
        let radius = Metre::from(*state.bulk.radius.value());
        let grid = Grid::for_radius(radius, CELL);
        let relief = eroded_relief(state, timeline.seed, &grid).unwrap();
        let (Values::F32(height), Values::U8(sea)) = (&relief.height.values, &relief.sea.values)
        else {
            panic!("the height is f32 and the sea mask u8")
        };
        let distance = sea_distance(&grid, radius, sea);
        let rain = precipitation(&climate, &grid, radius, height, sea, &distance);
        let map = steps(&climate, &grid, height, sea, &distance);
        let layers = surface::layers(
            &forcing,
            &climate,
            &grid,
            radius,
            &map,
            rain.as_ref(),
            height,
            sea,
            &relief.cones,
        )
        .unwrap();
        let Some((_, field)) = layers
            .fields
            .iter()
            .find(|(id, _)| id.0 == Code::of(MATERIAL))
        else {
            panic!("the surface layers hold a material")
        };
        let Values::U8(material) = &field.values else {
            panic!("the material is u8")
        };
        let mut land = 0.0;
        let mut share = [0.0; 7];
        for k in (0..grid.cell_count()).filter(|&k| sea[k] == 0) {
            let a = grid.area(k);
            land += a;
            share[usize::from(material[k])] += a;
        }
        if land == 0.0 {
            println!("{name}: no land, skipped");
            continue;
        }
        let pct = |m: Material| share[usize::from(surface::material_code(m))] / land * 100.0;
        println!(
            "{name}: share of land: ice {:.1} %, soil {:.1} %, regolith {:.1} %, rock {:.1} %, salt {:.1} %",
            pct(Material::Ice),
            pct(Material::Soil),
            pct(Material::Regolith),
            pct(Material::Rock),
            pct(Material::Salt),
        );
        done += 1;
    }
    assert!(done > 0, "no mars-like had surface layers");
}

/// #983: the snowfall of the Mars-like planets against Earth's cold end
/// (study 50 § 2.6). Per seed, the annual P of the band at 47.5° (both
/// hemispheres' mean) and of the coldest band, at the band's zonal mean
/// temperature, beside the inversion law. Printed, not asserted: the
/// law is Earth's, for air fed by an ocean. Asserted: no Mars-like
/// surface is an ice lid (#985).
#[test]
#[ignore = "heavy: draws the systems of twelve Mars-like seeds"]
fn the_mars_like_snowfall_census() {
    let year = JULIAN_YEAR_DAYS * DAY.0;
    let mut done = 0;
    for seed in MARS_LIKE_SEEDS {
        let timeline = &mars_like(seed);
        let BodyState::Planet(state) = timeline.keyframes[0].state() else {
            panic!("{}: not a planet", timeline.body)
        };
        let name = format!("{} (seed {seed})", timeline.body);
        // #985: Mars's crust is rock; an asked mars-like never draws an ice lid.
        let surface = state.surface.as_ref().expect("a Mars-like has a surface");
        for unit in &surface.terrain.units {
            assert_ne!(*unit.renewal.value(), Renewal::IceLid, "{name}");
        }
        let (Ok(forcing), Some(surface)) = (Forcing::read(state), state.surface.as_ref()) else {
            println!("{name}: no zonal climate, skipped");
            continue;
        };
        let Some(water) = forcing.water.as_ref() else {
            println!("{name}: no water cycle, skipped");
            continue;
        };
        let ocean = surface
            .water
            .ocean_share
            .map_or(0.0, |share| share.value().get());
        let annual =
            |f: &dyn Fn(usize) -> f64| (0..SEASON_STEPS).map(f).sum::<f64>() / SEASON_STEPS as f64;
        let bands: Vec<(f64, f64)> = (0..ZONAL_BANDS)
            .map(|b| {
                let t = annual(&|s| band_mean(&forcing, ocean, b, s));
                (t, annual(&|s| water.precipitation(b, s).0) * year)
            })
            .collect();
        let north = band_of(MID_LATITUDE_DEG.to_radians().sin());
        let mid = [north, ZONAL_BANDS - 1 - north];
        let mid_t = mid.iter().map(|&b| bands[b].0).sum::<f64>() / 2.0;
        let mid_p = mid.iter().map(|&b| bands[b].1).sum::<f64>() / 2.0;
        let (cold_t, cold_p) = bands
            .iter()
            .copied()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("36 bands");
        println!(
            "{name}: p_s {:.3} bar; at 47.5 deg T {mid_t:.0} K, P {mid_p:.3} mm/a, law {:.3} (ratio {:.2}); coldest band T {cold_t:.0} K, P {cold_p:.3} mm/a, law {:.3} (ratio {:.2})",
            surface
                .atmosphere
                .as_ref()
                .map_or(0.0, |air| air.surface_pressure.value().0),
            inversion_snowfall(mid_t),
            mid_p / inversion_snowfall(mid_t),
            inversion_snowfall(cold_t),
            cold_p / inversion_snowfall(cold_t),
        );
        done += 1;
    }
    assert!(done > 0, "no mars-like had a water cycle");
}

/// Definition: the default seeds of the ice reach census, those of study
/// 60's probe.
const DEFAULT_SEEDS: std::ops::RangeInclusive<u64> = 1..=60;

/// The planets of the default system of `seed`, as `map-generator system
/// --seed N` draws it.
fn default_system(seed: u64) -> Vec<Timeline> {
    use std::collections::BTreeMap;
    use system::planet::Chain;
    use system::{INPUTS_SCHEMA, Inputs, Request, SystemRequest, generate_with};
    use timeline::Seed;

    let inputs = Inputs {
        schema: INPUTS_SCHEMA,
        seed: Seed::new(seed),
        present: None,
        request: Request::System(SystemRequest {
            host_mass: None,
            metallicity: None,
            archetypes: BTreeMap::new(),
        }),
    };
    generate_with(&inputs, Chain).unwrap().timelines
}

/// #1018: where the water's ice lies (study 60 of the Wiki). For every
/// planet with an ice edge among the Mars-like seeds and the default
/// seeds: the profile's ice line, the edge of the ice sheets, their
/// share and the water's reach. Asserted: the sheets never cover more
/// than the reach. Printed otherwise.
#[test]
#[ignore = "heavy: draws the systems of twelve Mars-like and sixty default seeds"]
fn the_ice_reach_census() {
    let mut timelines: Vec<(String, Timeline)> = MARS_LIKE_SEEDS
        .map(|seed| (format!("mars-like seed {seed}"), mars_like(seed)))
        .collect();
    for seed in DEFAULT_SEEDS {
        for timeline in default_system(seed).into_iter().skip(1) {
            timelines.push((format!("default seed {seed}"), timeline));
        }
    }
    let mut done = 0;
    for (label, timeline) in &timelines {
        let BodyState::Planet(state) = timeline.keyframes[0].state() else {
            continue;
        };
        let Some(surface) = state.surface.as_ref() else {
            continue;
        };
        let Some(zonal) = surface.zonal.as_ref() else {
            continue;
        };
        if matches!(zonal.ice_edge.value(), IceEdge::None)
            && matches!(zonal.ice_sheet_edge.value(), IceEdge::None)
        {
            continue;
        }
        let radius = Metre::from(*state.bulk.radius.value());
        let reach = ice_reach(*surface.water.inventory.value(), radius).get();
        let share = zonal.ice_share.value().get();
        println!(
            "{label} {}: T {:.0} K, cycle {}, line {:?}, sheets {:?}, share {share:.4}, reach {reach:.4}",
            timeline.body,
            surface.climate.surface_temperature.value().0,
            zonal.water.is_some(),
            zonal.ice_edge.value(),
            zonal.ice_sheet_edge.value(),
        );
        assert!(share <= reach + 1e-12, "{label} {}", timeline.body);
        done += 1;
    }
    assert!(done > 0, "no planet with an ice edge");
}

/// #863: the share of each named biome (study 61) per archetype, over the
/// 15 km worlds `world::build` lays for the reference planets, by area
/// and in percent of the archetype's surface. Each world is built twice:
/// as drawn (the references are `Lifeless`, so no formation grows) and
/// as if its biosphere were `Modern`. Printed, not asserted beyond the
/// codes: the oracle (#865) compares them with legacy-final.
#[test]
#[ignore = "heavy: builds the 15 km worlds of every reference planet twice"]
fn the_biome_census() {
    use std::collections::BTreeMap;
    use timeline::fixtures::leaf;
    use timeline::{Biosphere, Trace};

    // archetype -> (area per biome code), per pass.
    let mut census: [BTreeMap<String, [f64; surface::BIOMES.len()]>; 2] = Default::default();
    for reference in references() {
        for (placement, timeline) in reference
            .drawn
            .placements
            .iter()
            .zip(&reference.timelines[1..])
        {
            let BodyState::Planet(state) = timeline.keyframes[0].state() else {
                continue;
            };
            let archetype = placement
                .trial
                .archetype
                .as_ref()
                .map_or("drawn".to_owned(), |a| a.0.as_str().to_owned());
            let grid = Grid::for_radius(Metre::from(*state.bulk.radius.value()), CELL);
            for (pass, modern) in [false, true].into_iter().enumerate() {
                let mut state = state.clone();
                if modern && let Some(surface) = state.surface.as_mut() {
                    surface.life = leaf(&mut Trace::new(), "surface.life", Biosphere::Modern);
                }
                let Ok((world, _)) = world::build(
                    &state,
                    timeline.seed,
                    grid.clone(),
                    timeline.body,
                    0,
                    system::ENGINE_VERSION,
                ) else {
                    continue;
                };
                let Some(Values::U8(biome)) = world
                    .field(&world::FieldId(Code::of(surface::BIOME)))
                    .map(|f| &f.values)
                else {
                    continue;
                };
                let row = census[pass]
                    .entry(archetype.clone())
                    .or_insert([0.0; surface::BIOMES.len()]);
                for (k, &b) in biome.iter().enumerate() {
                    assert!(surface::biome_from_code(b).is_some(), "code {b}");
                    row[usize::from(b)] += grid.area(k);
                }
            }
        }
    }
    for (pass, label) in ["as drawn", "as if Modern"].iter().enumerate() {
        println!("biome census, {label} (percent of the surface):");
        for (archetype, row) in &census[pass] {
            let total: f64 = row.iter().sum();
            let shares: Vec<String> = surface::BIOMES
                .iter()
                .filter(|b| row[usize::from(surface::biome_code(**b))] > 0.0)
                .map(|b| {
                    format!(
                        "{} {:.1}",
                        b.name(),
                        row[usize::from(surface::biome_code(*b))] / total * 100.0
                    )
                })
                .collect();
            println!("  {archetype}: {}", shares.join(", "));
        }
    }
    assert!(!census[0].is_empty(), "no reference planet has a surface");
}
