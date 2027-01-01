use super::*;
use crate::grid::Grid;
use crate::relief::sea_mask;
use crate::stats::distance_to;
use science::energy_balance::spatial::surface_lapse_rate;
use science::radiation::gases::Weights;
use science::units::{
    Bar, Fraction, Kelvin, KilogramPerSquareMetreSecond, Metre, Radian, WattPerSquareMetre,
};
use timeline::fixtures::{earth_like_fixture, leaf};
use timeline::{SEASON_STEPS, Trace, ZONAL_BANDS, ZonalWater};

const RADIUS: Metre = Metre(6.371e6);

/// The `x = sin φ` of cell `k`.
fn x_of(grid: &Grid, k: usize) -> f64 {
    grid.point(k)[2]
}

/// A profile whose land and sea rows are `land(band, step)` and
/// `sea(band, step)`.
pub(super) fn profile(
    land: impl Fn(usize, usize) -> f64,
    sea: impl Fn(usize, usize) -> f64,
) -> SeasonalProfile {
    let rows = |f: &dyn Fn(usize, usize) -> f64| {
        (0..ZONAL_BANDS)
            .map(|b| std::array::from_fn(|s| Kelvin(f(b, s))))
            .collect()
    };
    SeasonalProfile::new(rows(&land), rows(&sea)).unwrap()
}

pub(super) fn forcing(profile: SeasonalProfile, lapse: f64) -> Forcing {
    Forcing {
        profile,
        ice_edge: IceEdge::None,
        ice_sheet_edge: IceEdge::None,
        lapse,
        water: None,
        air: Weights::default(),
        pressure: Bar(0.0),
        gravity: MetrePerSecondSquared(9.81),
        // No turn, no wet and dry side of the land (`land_wave`).
        rotation: science::units::Day(f64::INFINITY),
        other_sea: false,
    }
}

/// The centre of band `i`, `x_i = −1 + (i + ½) h`.
fn centre(i: usize) -> f64 {
    -1.0 + (i as f64 + 0.5) * BAND_WIDTH
}

/// A mixed sea mask: the sea where the cell's first coordinate is
/// positive, so every band holds land and sea on a 16-grid.
fn half_sea(grid: &Grid) -> Vec<u8> {
    (0..grid.cell_count())
        .map(|k| u8::from(grid.point(k)[0] > 0.0))
        .collect()
}

#[test]
fn the_sea_distance_is_zero_at_sea_and_positive_on_land() {
    let grid = Grid::new(16);
    let n = grid.cell_count();
    let dry = sea_distance(&grid, RADIUS, &vec![0; n]);
    assert!(dry.iter().all(|d| *d == f32::INFINITY));
    let sea = half_sea(&grid);
    let distance = sea_distance(&grid, RADIUS, &sea);
    assert!((0..n).any(|k| sea[k] == 0) && (0..n).any(|k| sea[k] == 1));
    for k in 0..n {
        if sea[k] == 1 {
            assert_eq!(distance[k], 0.0);
        } else {
            assert!(distance[k] > 0.0 && distance[k].is_finite());
        }
    }
}

#[test]
#[should_panic]
fn the_sea_distance_needs_one_flag_per_cell() {
    let grid = Grid::new(16);
    sea_distance(&grid, RADIUS, &[1; 3]);
}

#[test]
fn a_linear_profile_is_reproduced() {
    let (a, b) = (250.0, 40.0);
    let rows: [f64; ZONAL_BANDS] = std::array::from_fn(|i| a + b * centre(i));
    let grid = Grid::new(24);
    let mut polar = 0;
    for k in 0..grid.cell_count() {
        let x = x_of(&grid, k);
        if x.abs() > 1.0 - BAND_WIDTH / 2.0 {
            polar += 1;
        }
        assert!((band_value(&rows, x) - (a + b * x)).abs() < 1e-9, "x={x}");
    }
    assert!(polar > 0, "the grid has cells beyond the outermost centres");
    for x in [-1.0, 1.0, centre(0), centre(17), centre(35), 0.0] {
        assert!((band_value(&rows, x) - (a + b * x)).abs() < 1e-9, "x={x}");
    }
    // Through `steps` too, on a dry world without lapse (f32 output).
    let p = profile(|i, _| a + b * centre(i), |i, _| a + b * centre(i));
    let grid = Grid::new(12);
    let n = grid.cell_count();
    let out = steps(
        &forcing(p, 0.0),
        &grid,
        &vec![0.0; n],
        &vec![0; n],
        &sea_distance(&grid, RADIUS, &vec![0; n]),
    );
    for k in 0..n {
        let expected = a + b * x_of(&grid, k);
        for s in 0..SEASON_STEPS {
            assert!((f64::from(out.at(s, k)) - expected).abs() < 1e-4);
        }
    }
}

#[test]
fn the_coast_keeps_each_bands_land_mean() {
    let grid = Grid::new(16);
    let n = grid.cell_count();
    let sea = half_sea(&grid);
    let distance = sea_distance(&grid, RADIUS, &sea);
    let factors = coast_factors(&grid, &sea, &distance);
    assert_eq!(factors.len(), n);
    let (land_row, sea_row) = (290.0, 280.0);
    let p = profile(|_, s| land_row + s as f64, |_, s| sea_row - s as f64);
    let out = steps(&forcing(p, 0.0), &grid, &vec![0.0; n], &sea, &distance);
    let mut bands = 0;
    for band in 0..ZONAL_BANDS {
        let cells: Vec<usize> = (0..n)
            .filter(|&k| sea[k] == 0 && band_of(x_of(&grid, k)) == band)
            .collect();
        if cells.is_empty() {
            continue;
        }
        bands += 1;
        let area: f64 = cells.iter().map(|&k| grid.area(k)).sum();
        // The factors average to 1 over the band's land, exactly.
        let mean: f64 = cells
            .iter()
            .map(|&k| grid.area(k) * factors[k])
            .sum::<f64>()
            / area;
        assert!((mean - 1.0).abs() < 1e-9, "band {band}: {mean}");
        // So the band's land keeps the land row, to the f32 output.
        for s in 0..SEASON_STEPS {
            let t: f64 = cells
                .iter()
                .map(|&k| grid.area(k) * f64::from(out.at(s, k)))
                .sum::<f64>()
                / area;
            assert!(
                (t - (land_row + s as f64)).abs() < 1e-4,
                "band {band}, step {s}: {t}"
            );
        }
    }
    assert!(bands > 30, "{bands} bands hold land");
    // The coast is damped, the interior amplified.
    let land: Vec<usize> = (0..n).filter(|&k| sea[k] == 0).collect();
    assert!(land.iter().any(|&k| factors[k] < 1.0));
    assert!(land.iter().any(|&k| factors[k] > 1.0));
    assert!((0..n).filter(|&k| sea[k] == 1).all(|k| factors[k] == 0.0));
}

#[test]
fn sea_is_not_cooled_with_depth() {
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let heights: Vec<f32> = (0..n)
        .map(|k| if k % 2 == 0 { -4000.0 } else { 500.0 })
        .collect();
    let sea = sea_mask(&grid, &heights, Some(Fraction::new(0.5).unwrap()));
    let p = profile(
        |b, s| 270.0 + b as f64 + s as f64,
        |b, s| 280.0 + b as f64 - s as f64,
    );
    let rows =
        |s: usize| -> [f64; ZONAL_BANDS] { std::array::from_fn(|b| 280.0 + b as f64 - s as f64) };
    let out = steps(
        &forcing(p, 6.5e-3),
        &grid,
        &heights,
        &sea,
        &sea_distance(&grid, RADIUS, &sea),
    );
    assert!(sea.contains(&1));
    for k in (0..n).filter(|&k| sea[k] == 1) {
        assert!(heights[k] < 0.0);
        for s in 0..SEASON_STEPS {
            let expected = band_value(&rows(s), x_of(&grid, k));
            assert!((f64::from(out.at(s, k)) - expected).abs() < 1e-4);
        }
    }
}

#[test]
fn a_dry_world_uses_the_land_row() {
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let heights: Vec<f32> = (0..n)
        .map(|k| (k as f32 * 37.0) % 2000.0 - 1000.0)
        .collect();
    let sea = sea_mask(&grid, &heights, None);
    assert!(sea.iter().all(|&s| s == 0));
    let lapse = 3.9e-3;
    let p = profile(|b, s| 250.0 + b as f64 + 2.0 * s as f64, |_, _| 100.0);
    let land = |s: usize| -> [f64; ZONAL_BANDS] {
        std::array::from_fn(|b| 250.0 + b as f64 + 2.0 * s as f64)
    };
    let out = steps(
        &forcing(p, lapse),
        &grid,
        &heights,
        &sea,
        &sea_distance(&grid, RADIUS, &sea),
    );
    assert_eq!(out.cell_count(), n);
    let mut warmed = 0;
    for (k, &h) in heights.iter().enumerate() {
        for s in 0..SEASON_STEPS {
            let row = band_value(&land(s), x_of(&grid, k));
            let expected = row - lapse * f64::from(h);
            assert!((f64::from(out.at(s, k)) - expected).abs() < 1e-4);
            if h < 0.0 && f64::from(out.at(s, k)) > row {
                warmed += 1;
            }
        }
    }
    assert!(warmed > 0, "cells below the datum are warmed");
}

#[test]
fn an_ocean_world_uses_the_sea_row() {
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let heights: Vec<f32> = (0..n).map(|k| -(k as f32 % 300.0) - 1.0).collect();
    let sea = sea_mask(&grid, &heights, Some(Fraction::new(1.0).unwrap()));
    assert!(sea.iter().all(|&s| s == 1));
    let p = profile(|_, _| 400.0, |b, s| 260.0 + b as f64 + s as f64);
    let rows =
        |s: usize| -> [f64; ZONAL_BANDS] { std::array::from_fn(|b| 260.0 + b as f64 + s as f64) };
    let out = steps(
        &forcing(p, 6.5e-3),
        &grid,
        &heights,
        &sea,
        &sea_distance(&grid, RADIUS, &sea),
    );
    for k in 0..n {
        for s in 0..SEASON_STEPS {
            let expected = band_value(&rows(s), x_of(&grid, k));
            assert!((f64::from(out.at(s, k)) - expected).abs() < 1e-4);
        }
    }
}

#[test]
fn the_height_cools_by_the_lapse_rate() {
    let grid = Grid::new(16);
    let n = grid.cell_count();
    let sea = half_sea(&grid);
    let distance = distance_to(
        &grid,
        RADIUS,
        &sea.iter().map(|&s| s == 1).collect::<Vec<_>>(),
        None,
    );
    // Two land cells of one band at the same distance from the sea.
    let (a, b) = (0..n)
        .filter(|&k| sea[k] == 0)
        .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
        .find(|&(a, b)| {
            sea[b] == 0
                && band_of(x_of(&grid, a)) == band_of(x_of(&grid, b))
                && distance[a] == distance[b]
        })
        .expect("a pair of land cells of one band at the same distance");
    let mut heights = vec![0.0; n];
    heights[a] = 200.0;
    heights[b] = 1200.0;
    let lapse = 3.9e-3;
    // Rows constant in x, so both cells read the same rows.
    let p = profile(|_, s| 285.0 + s as f64, |_, s| 280.0 - s as f64);
    let out = steps(
        &forcing(p, lapse),
        &grid,
        &heights,
        &sea,
        &sea_distance(&grid, RADIUS, &sea),
    );
    for s in 0..SEASON_STEPS {
        let drop = f64::from(out.at(s, a)) - f64::from(out.at(s, b));
        assert!((drop - lapse * 1000.0).abs() < 1e-4, "step {s}: {drop}");
    }
}

#[test]
fn the_forcing_reads_the_present_surface() {
    let mut trace = Trace::new();
    let mut state = earth_like_fixture(&mut trace, 4.57);
    assert_eq!(Forcing::read(&state), Err(ClimateError::NoZonalProfile));
    let p = profile(|_, _| 288.0, |_, _| 288.0);
    let surface = state.surface.as_mut().unwrap();
    surface.zonal = Some(timeline::ZonalClimate {
        ice_edge: leaf(&mut trace, "zonal.ice-edge", IceEdge::Cap { x: 0.9 }),
        ice_sheet_edge: leaf(&mut trace, "zonal.ice-sheet-edge", IceEdge::Cap { x: 0.95 }),
        ice_share: leaf(&mut trace, "zonal.ice-share", Fraction::new(0.05).unwrap()),
        profile: leaf(&mut trace, "zonal.profile", p.clone()),
        water: None,
    });
    let forcing = Forcing::read(&state).unwrap();
    assert_eq!(forcing.profile, p);
    assert_eq!(forcing.ice_edge, IceEdge::Cap { x: 0.9 });
    assert_eq!(forcing.ice_sheet_edge, IceEdge::Cap { x: 0.95 });
    // The fixture's air: N₂ 0.78 bar, O₂ 0.21 bar, 1 bar, 288 K.
    let air = Weights {
        n2: 0.78,
        o2: 0.21,
        ..Weights::default()
    }
    .partial_pressures();
    let expected = surface_lapse_rate(
        Bar(1.0),
        *state.bulk.surface_gravity.value(),
        &air,
        Kelvin(288.0),
    );
    assert!(expected > 0.0);
    assert_eq!(forcing.lapse, expected);
    // The cycle is not published: none. Air, pressure and gravity are read.
    assert_eq!(forcing.water, None);
    assert_eq!(forcing.pressure, Bar(1.0));
    assert_eq!(forcing.air.n2, 0.78);
    assert_eq!(forcing.gravity, *state.bulk.surface_gravity.value());
    // A published cycle is carried as it is.
    let flux = |f: f64| vec![[KilogramPerSquareMetreSecond(f); SEASON_STEPS]; ZONAL_BANDS];
    let water = ZonalWater::new(
        flux(3e-5),
        flux(0.0),
        vec![[WattPerSquareMetre(100.0); SEASON_STEPS]; ZONAL_BANDS],
        Radian(0.5),
    )
    .unwrap();
    state
        .surface
        .as_mut()
        .unwrap()
        .zonal
        .as_mut()
        .unwrap()
        .water = Some(leaf(&mut trace, "zonal.water", water.clone()));
    assert_eq!(Forcing::read(&state).unwrap().water, Some(water));
    // The sea is water's; without a liquid no sea, so not another one.
    assert!(!forcing.other_sea);
    let liquid = state.surface.as_mut().unwrap().liquid.as_mut().unwrap();
    liquid.kind = leaf(&mut trace, "liquid.kind", timeline::LiquidKind::Nitrogen);
    assert!(Forcing::read(&state).unwrap().other_sea);
    // No air: no lapse.
    state.surface.as_mut().unwrap().atmosphere = None;
    assert_eq!(Forcing::read(&state).unwrap().lapse, 0.0);
}

/// Source: the coast weights at 50, 680 and 1360 km, 0.07, 0.63 and 0.86
/// (`docs/science/surface-temperature.md`, "What the map does",
/// derived), to their last digit, as `(km, w)`.
const WEIGHTS: [(f64, f64); 3] = [(50.0, 0.07), (680.0, 0.63), (1360.0, 0.86)];

/// Definition: the half-unit of the last digit [`WEIGHTS`] print.
const WEIGHT_DIGIT: f64 = 0.005;

#[test]
fn coast_weight_at_its_distances() {
    use super::steps::coast_weight;
    for (km, expected) in WEIGHTS {
        let w = coast_weight(Metre(km * 1e3));
        assert!((w - expected).abs() <= WEIGHT_DIGIT, "w({km} km) = {w}");
    }
    assert_eq!(coast_weight(Metre(f64::INFINITY)), 1.0);
}

#[test]
fn a_sea_of_another_liquid_keeps_the_global_mean() {
    // A small sea far below the mean height: measured from it, the lapse
    // rate would cool the whole body (#773).
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let mut heights = vec![3000.0; n];
    let mut sea = vec![0; n];
    heights[0] = -50.0;
    sea[0] = 1;
    let mut f = forcing(profile(|_, _| 90.0, |_, _| 90.0), 0.6e-3);
    f.other_sea = true;
    let out = steps(
        &f,
        &grid,
        &heights,
        &sea,
        &sea_distance(&grid, RADIUS, &sea),
    );
    let (mut sum, mut total) = (0.0, 0.0);
    for k in 0..n {
        sum += grid.area(k) * f64::from(out.at(0, k));
        total += grid.area(k);
    }
    assert!((sum / total - 90.0).abs() < 1e-4, "{}", sum / total);
    // The sea's surface is 3000 m under the land: warmer by the lapse.
    let gap = f64::from(out.at(0, 0)) - f64::from(out.at(0, 1));
    assert!((gap - 1.8).abs() < 1e-4, "{gap}");
}
