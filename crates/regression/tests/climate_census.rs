//! The census of the coast factor `w / <w>` on 15 km worlds of the
//! reference planets (tier 3): the map's coast weighting has no cap
//! (study 43; `docs/science/surface-temperature.md`, "Where it departs
//! from the science"), so a band with little land can give a large
//! factor to a few cells. This prints, per band, the largest factor of
//! each planet's land and the area-weighted mean (which must be 1).

use regression::references;
use science::energy_balance::moisture::latent_heat;
use science::units::{Kelvin, Metre};
use system::ArchetypeId;
use timeline::{BodyState, Code, SEASON_STEPS, ZONAL_BANDS};
use world::Values;
use world::climate::{
    BAND_WIDTH, Forcing, band_of, coast_factors, halves, koppen, precipitation,
    precipitation_fields, seasons, steps, wetness,
};
use world::grid::Grid;
use world::relief::generate;

/// Definition: the census grid's cell size, 15 km, the heavy tier's
/// world resolution.
const CELL: Metre = Metre(15e3);

#[test]
#[ignore = "heavy: generates the 15 km reliefs of the reference planets"]
fn the_coast_factor_census() {
    let mut worst = (0.0_f64, String::new(), 0);
    for reference in references() {
        for timeline in &reference.timelines[1..] {
            let BodyState::Planet(state) = timeline.keyframes[0].state() else {
                continue;
            };
            if state.surface.is_none() {
                continue;
            }
            let radius = Metre::from(*state.bulk.radius.value());
            let grid = Grid::for_radius(radius, CELL);
            let relief = generate(state, timeline.seed, &grid).unwrap();
            let Values::U8(sea) = &relief.sea.values else {
                panic!("the sea mask is u8")
            };
            let factors = coast_factors(&grid, radius, sea);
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

#[test]
#[ignore = "heavy: generates the 15 km worlds of the reference planets"]
fn the_precipitation_census() {
    for reference in references() {
        for timeline in &reference.timelines[1..] {
            let BodyState::Planet(state) = timeline.keyframes[0].state() else {
                continue;
            };
            if state.surface.is_none() {
                continue;
            }
            let radius = Metre::from(*state.bulk.radius.value());
            let grid = Grid::for_radius(radius, CELL);
            let relief = generate(state, timeline.seed, &grid).unwrap();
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
            let Some(rain) = precipitation(&forcing, &grid, radius, height, sea) else {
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
                            let t = (1.0 - ocean) * forcing.profile.land(b, s).0
                                + ocean * forcing.profile.sea(b, s).0;
                            latent_heat(Kelvin(t)) * water.evaporation(b, s).0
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
            let relief = generate(state, timeline.seed, &grid).unwrap();
            let (Values::F32(height), Values::U8(sea)) =
                (&relief.height.values, &relief.sea.values)
            else {
                panic!("the height is f32 and the sea mask u8")
            };
            let Some(rain) = precipitation(&forcing, &grid, radius, height, sea) else {
                println!("{name}: no water cycle, skipped");
                continue;
            };
            let map = steps(&forcing, &grid, radius, height, sea);
            let seasons = seasons(&map, *state.orbit.period.value()).unwrap();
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
