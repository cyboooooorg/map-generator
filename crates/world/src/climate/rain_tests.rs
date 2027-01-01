use super::*;
use crate::climate::BAND_WIDTH;
use crate::climate::{coastal_air, sea_distance};
use crate::stats::distance_to;
use science::radiation::gases::Weights;
use science::units::{
    Bar, Kelvin, KilogramPerSquareMetreSecond, MetrePerSecondSquared, Radian, WattPerSquareMetre,
};
use timeline::{IceEdge, SeasonalProfile, ZonalWater};

const RADIUS: Metre = Metre(6.371e6);
/// A band that sits in the westerlies, poleward of `EDGE`.
const WESTERLY_X: f64 = 0.75;
const EDGE: f64 = 0.5;

fn centre(i: usize) -> f64 {
    -1.0 + (i as f64 + 0.5) * BAND_WIDTH
}

/// A forcing of an Earth-like air at 1 bar whose sea rows are `sea(band)`
/// and whose rain is `rain(band, step)`.
fn forcing(sea: impl Fn(usize) -> f64, rain: impl Fn(usize, usize) -> f64) -> Forcing {
    let rows = |f: &dyn Fn(usize) -> f64| {
        (0..ZONAL_BANDS)
            .map(|b| std::array::from_fn(|_| Kelvin(f(b))))
            .collect::<Vec<_>>()
    };
    let evaporation = (0..ZONAL_BANDS)
        .map(|b| std::array::from_fn(|s| KilogramPerSquareMetreSecond(rain(b, s))))
        .collect();
    let net = (0..ZONAL_BANDS)
        .map(|_| [KilogramPerSquareMetreSecond(0.0); SEASON_STEPS])
        .collect();
    Forcing {
        profile: SeasonalProfile::new(rows(&|_| 288.0), rows(&sea)).unwrap(),
        ice_edge: IceEdge::None,
        ice_sheet_edge: IceEdge::None,
        lapse: 0.0,
        water: Some(
            ZonalWater::new(
                evaporation,
                net,
                vec![[WattPerSquareMetre(100.0); SEASON_STEPS]; ZONAL_BANDS],
                Radian(EDGE),
            )
            .unwrap(),
        ),
        air: Weights {
            n2: 0.78,
            o2: 0.21,
            ar: 0.01,
            ..Weights::default()
        },
        pressure: Bar(1.0),
        gravity: MetrePerSecondSquared(9.81),
        // No turn, no wet and dry side of the land (`land_wave`).
        rotation: science::units::Day(f64::INFINITY),
        other_sea: false,
    }
}

/// A rain that varies with band and step, always positive.
fn varied(b: usize, s: usize) -> f64 {
    2e-5 + 1e-6 * (b % 5) as f64 + 1e-7 * s as f64
}

fn longitude(grid: &Grid, k: usize) -> f64 {
    let p = grid.point(k);
    p[1].atan2(p[0])
}

/// Land inside a wide continent (longitude within one radian of 0), sea
/// elsewhere.
fn continent(grid: &Grid) -> Vec<u8> {
    (0..grid.cell_count())
        .map(|k| u8::from(longitude(grid, k).abs() >= 1.0))
        .collect()
}

/// A ridge of `metres` on the land cells of longitude within 0.1 rad of 0
/// and `x` within 0.1 of `WESTERLY_X`; the cells of `sea` stay at 0.
fn ridge(grid: &Grid, sea: &[u8], metres: f32) -> Vec<f32> {
    (0..grid.cell_count())
        .map(|k| {
            let on = sea[k] == 0
                && longitude(grid, k).abs() < 0.1
                && (grid.point(k)[2] - WESTERLY_X).abs() < 0.1;
            if on { metres } else { 0.0 }
        })
        .collect()
}

/// A sea with one land strip, a ridge on it, in the westerlies.
fn strip(grid: &Grid) -> (Vec<u8>, Vec<f32>) {
    let sea: Vec<u8> = (0..grid.cell_count())
        .map(|k| u8::from(longitude(grid, k).abs() >= 0.1))
        .collect();
    let height = ridge(grid, &sea, 2000.0);
    (sea, height)
}

/// The cells of the band of `WESTERLY_X` within 0.03 of it, as
/// `(longitude, cell)` sorted west to east.
fn parallel(grid: &Grid) -> Vec<(f64, usize)> {
    let mut cells: Vec<(f64, usize)> = (0..grid.cell_count())
        .filter(|&k| (grid.point(k)[2] - WESTERLY_X).abs() < 0.03)
        .map(|k| (longitude(grid, k), k))
        .collect();
    cells.sort_by(|a, b| a.0.total_cmp(&b.0));
    cells
}

/// A sea cell at the same `x` as `k` (a cell of another face, turned
/// about the axis), where the scale and the band rain are those of `k`.
fn sea_twin(grid: &Grid, sea: &[u8], k: usize) -> usize {
    let x = grid.point(k)[2];
    (0..grid.cell_count())
        .filter(|&j| sea[j] == 1 && (grid.point(j)[2] - x).abs() <= 1e-12)
        .max_by(|&a, &b| {
            let far = |j: usize| (longitude(grid, j) - longitude(grid, k)).abs();
            far(a).total_cmp(&far(b))
        })
        .expect("a sea cell at the same x")
}

fn band_means(rain: &Rain, grid: &Grid, step: usize) -> (Vec<f64>, Vec<f64>) {
    let (mut sum, mut area) = (vec![0.0; ZONAL_BANDS], vec![0.0; ZONAL_BANDS]);
    for k in 0..grid.cell_count() {
        let b = band_of(grid.point(k)[2]);
        sum[b] += grid.area(k) * f64::from(rain.at(step, k));
        area[b] += grid.area(k);
    }
    (sum, area)
}

fn assert_bands_kept(forcing: &Forcing, rain: &Rain, grid: &Grid) {
    let water = forcing.water.as_ref().unwrap();
    for k in 0..grid.cell_count() {
        for s in 0..SEASON_STEPS {
            let v = rain.at(s, k);
            assert!(v.is_finite() && v >= 0.0, "cell {k} step {s}: {v}");
        }
    }
    let mut checked = 0;
    for s in 0..SEASON_STEPS {
        let (sum, area) = band_means(rain, grid, s);
        for b in (0..ZONAL_BANDS).filter(|&b| area[b] > 0.0) {
            let want = water.precipitation(b, s).0;
            let got = sum[b] / area[b];
            assert!((got - want).abs() <= 1e-6 * want, "band {b} step {s}");
            checked += 1;
        }
    }
    assert!(checked > 12 * 30);
}

#[test]
fn no_water_no_rain() {
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let mut f = forcing(|_| 288.0, varied);
    f.water = None;
    assert!(
        precipitation(
            &f,
            &grid,
            RADIUS,
            &vec![0.0; n],
            &vec![0; n],
            &sea_distance(&grid, RADIUS, &vec![0; n]),
            &vec![0.0; grid.cell_count()]
        )
        .is_none()
    );
}

#[test]
fn each_band_keeps_the_engines_rain() {
    let grid = Grid::new(24);
    let sea = continent(&grid);
    let height: Vec<f32> = ridge(&grid, &sea, 2000.0)
        .iter()
        .zip(&sea)
        .map(|(&r, &s)| if s == 0 { r + 300.0 } else { -2000.0 })
        .collect();
    let f = forcing(|_| 288.0, varied);
    let rain = precipitation(
        &f,
        &grid,
        RADIUS,
        &height,
        &sea,
        &sea_distance(&grid, RADIUS, &sea),
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    assert_eq!(rain.cell_count(), grid.cell_count());
    assert_bands_kept(&f, &rain, &grid);
}

#[test]
fn inland_cells_are_drier() {
    let grid = Grid::new(24);
    let n = grid.cell_count();
    let sea = continent(&grid);
    let f = forcing(|_| 288.0, |_, _| 3e-5);
    let rain = precipitation(
        &f,
        &grid,
        RADIUS,
        &vec![0.0; n],
        &sea,
        &sea_distance(&grid, RADIUS, &sea),
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    let wet: Vec<bool> = sea.iter().map(|&s| s == 1).collect();
    let distance = distance_to(&grid, RADIUS, &wet, None);
    let band = band_of(0.0);
    let land: Vec<usize> = (0..n)
        .filter(|&k| sea[k] == 0 && band_of(grid.point(k)[2]) == band)
        .collect();
    let coast = *land
        .iter()
        .min_by(|&&a, &&b| distance[a].total_cmp(&distance[b]))
        .unwrap();
    let deep = *land
        .iter()
        .max_by(|&&a, &&b| distance[a].total_cmp(&distance[b]))
        .unwrap();
    assert!(distance[deep] > distance[coast]);
    // Each cell against a sea cell at its own `x`: the scale, continuous
    // in `x`, and the band rain cancel, the decay remains.
    let (coast_sea, deep_sea) = (sea_twin(&grid, &sea, coast), sea_twin(&grid, &sea, deep));
    for s in [0, 7] {
        let (c, d) = (
            f64::from(rain.at(s, coast)) / f64::from(rain.at(s, coast_sea)),
            f64::from(rain.at(s, deep)) / f64::from(rain.at(s, deep_sea)),
        );
        assert!(c > d);
        let ratio = inland_decay(Metre(f64::from(distance[coast])))
            / inland_decay(Metre(f64::from(distance[deep])));
        assert!((c / d - ratio).abs() <= 1e-6 * ratio, "step {s}");
    }
}

/// A ridge inside a continent: the lee cell is land, so the shadow
/// (which the sea resets) stays over it.
#[test]
fn the_lee_is_drier_than_the_windward_side() {
    let grid = Grid::new(24);
    let sea = continent(&grid);
    let height = ridge(&grid, &sea, 2000.0);
    let f = forcing(|_| 288.0, |_, _| 3e-5);
    let rain = precipitation(
        &f,
        &grid,
        RADIUS,
        &height,
        &sea,
        &sea_distance(&grid, RADIUS, &sea),
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    let cells = parallel(&grid);
    let ridge: Vec<usize> = cells
        .iter()
        .map(|c| c.1)
        .filter(|&k| height[k] > 0.0)
        .collect();
    assert!(!ridge.is_empty());
    let (first, last) = (
        longitude(&grid, ridge[0]),
        longitude(&grid, *ridge.last().unwrap()),
    );
    let west = cells.iter().rfind(|c| c.0 < first).unwrap().1;
    let east = cells.iter().find(|c| c.0 > last).unwrap().1;
    let top = ridge[0];
    for s in [0, 5] {
        let (w, e, r) = (rain.at(s, west), rain.at(s, east), rain.at(s, top));
        assert!(e < w, "step {s}: lee {e} against windward {w}");
        // The cells are wider than the local base: no windward rise, the
        // ridge only stands over the lee.
        assert!(r > e, "step {s}: ridge {r} against lee {e}");
    }
}

#[test]
fn a_world_without_sea_keeps_its_rain() {
    let grid = Grid::new(24);
    let n = grid.cell_count();
    let height: Vec<f32> = (0..n).map(|k| (k % 7) as f32 * 300.0).collect();
    let f = forcing(|_| 288.0, varied);
    let rain = precipitation(
        &f,
        &grid,
        RADIUS,
        &height,
        &vec![0; n],
        &sea_distance(&grid, RADIUS, &vec![0; n]),
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    assert_bands_kept(&f, &rain, &grid);
}

#[test]
fn a_boiling_band_casts_no_shadow() {
    let grid = Grid::new(24);
    let (sea, height) = strip(&grid);
    let band = band_of(WESTERLY_X);
    let f = forcing(|b| if b == band { 400.0 } else { 288.0 }, |_, _| 3e-5);
    let rain = precipitation(
        &f,
        &grid,
        RADIUS,
        &height,
        &sea,
        &sea_distance(&grid, RADIUS, &sea),
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    assert_bands_kept(&f, &rain, &grid);
    let cells = parallel(&grid);
    let in_band: Vec<(f64, usize)> = cells
        .into_iter()
        .filter(|c| band_of(grid.point(c.1)[2]) == band)
        .collect();
    let ridge: Vec<usize> = in_band
        .iter()
        .map(|c| c.1)
        .filter(|&k| height[k] > 0.0)
        .collect();
    let first = longitude(&grid, ridge[0]);
    let last = longitude(&grid, *ridge.last().unwrap());
    let west = in_band.iter().rfind(|c| c.0 < first).unwrap().1;
    let east = in_band.iter().find(|c| c.0 > last).unwrap().1;
    let of = |k: usize, s: usize| {
        let x = grid.point(k)[2];
        f64::from(rain.at(s, k)) / band_value(&std::array::from_fn(|_| 3e-5), x)
    };
    for s in [0, 5] {
        let (w, e) = (of(west, s), of(east, s));
        assert!((w - e).abs() <= 1e-6 * w, "step {s}: {w} against {e}");
    }
}

#[test]
fn a_trench_under_the_sea_casts_nothing() {
    let grid = Grid::new(24);
    let (sea, height) = strip(&grid);
    let f = forcing(|_| 288.0, varied);
    let trench = (0..grid.cell_count())
        .find(|&k| {
            sea[k] == 1 && (grid.point(k)[2] - WESTERLY_X).abs() < 0.03 && longitude(&grid, k) > 0.1
        })
        .unwrap();
    let mut deep = height.clone();
    deep[trench] = -4000.0;
    let distance = sea_distance(&grid, RADIUS, &sea);
    let flat = precipitation(
        &f,
        &grid,
        RADIUS,
        &height,
        &sea,
        &distance,
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    let trenched = precipitation(
        &f,
        &grid,
        RADIUS,
        &deep,
        &sea,
        &distance,
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    assert_eq!(flat, trenched);
}

/// Definition: the table interpolates the engine's own moist ascent and
/// scale height, so it must read what the direct computation gives.
#[test]
fn the_reach_table_matches_the_direct_ascent() {
    let f = forcing(|_| 288.0, varied);
    let table = ReachTable::new(&f, 2000.0);
    let (band, step) = (10, 3);
    let air = f.air.partial_pressures();
    let (t, p) = moist_ascent(
        &air,
        f.profile.sea(band, step),
        f.pressure,
        f.gravity,
        Metre(1234.0),
    );
    let direct = LEE_FACTOR * saturation_scale_height(&air, t, p, f.gravity).0;
    let read = table.reach(step, 1234.0, centre(band));
    assert!(direct.is_finite());
    assert!(
        (read - direct).abs() <= 1e-3 * direct,
        "{read} against {direct}"
    );
}

/// Past a sea, the shadow is gone: a cell of an island east of a ridge,
/// across a sea, gets the rain of the same cell with no ridge upwind.
#[test]
fn the_sea_resets_the_shadow() {
    let grid = Grid::new(24);
    let n = grid.cell_count();
    // A small body, so that the island lies inside the upwind window:
    // land within 0.1 rad of the ridge's meridian, an island from 0.4 to
    // 0.6 rad (250 to 400 km east along the parallel), sea between.
    let radius = Metre(1.0e6);
    let lon = |k: usize| longitude(&grid, k);
    let sea: Vec<u8> = (0..n)
        .map(|k| u8::from(!(lon(k).abs() < 0.1 || (0.4..0.6).contains(&lon(k)))))
        .collect();
    let height = ridge(&grid, &sea, 2000.0);
    let f = forcing(|_| 288.0, |_, _| 3e-5);
    let distance = sea_distance(&grid, radius, &sea);
    let shadowed = precipitation(
        &f,
        &grid,
        radius,
        &height,
        &sea,
        &distance,
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    let flat = precipitation(
        &f,
        &grid,
        radius,
        &vec![0.0; n],
        &sea,
        &distance,
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    let cells = parallel(&grid);
    let island = cells.iter().find(|c| c.0 > 0.4 && sea[c.1] == 0).unwrap().1;
    // The scale differs with the ridge: compare each cell to a sea cell
    // at its own `x`, far from the ridge, in both worlds.
    let open = sea_twin(&grid, &sea, island);
    for s in [0, 5] {
        let with = f64::from(shadowed.at(s, island)) / f64::from(shadowed.at(s, open));
        let without = f64::from(flat.at(s, island)) / f64::from(flat.at(s, open));
        assert!(
            (with - without).abs() <= 1e-6 * without,
            "step {s}: {with} against {without}"
        );
    }
}

/// The lee's reach is read at the top of the land run, `h + h_r`: a low
/// island hill behind a strait keeps the reach of its own crest, not the
/// reach of a 4000 m range across the strait within the window.
#[test]
fn the_reach_is_read_at_the_land_runs_top() {
    let grid = Grid::new(24);
    let n = grid.cell_count();
    // A small body, so that the range lies inside the window: a range of
    // 4000 m within 0.15 rad of the meridian, a strait to 0.35 rad, an
    // island to 0.9 rad with a 300 m hill on its western 0.15 rad.
    let radius = Metre(1.0e6);
    let lon = |k: usize| longitude(&grid, k);
    let sea: Vec<u8> = (0..n)
        .map(|k| u8::from(!(lon(k).abs() < 0.15 || (0.35..0.9).contains(&lon(k)))))
        .collect();
    let height: Vec<f32> = (0..n)
        .map(|k| match lon(k) {
            l if l.abs() < 0.15 => 4000.0,
            l if (0.35..0.5).contains(&l) => 300.0,
            _ => 0.0,
        })
        .zip(&sea)
        .map(|(h, &s)| if s == 1 { 0.0 } else { h })
        .collect();
    let wet: Vec<bool> = sea.iter().map(|&s| s == 1).collect();
    let f = forcing(|_| 288.0, |_, _| 3e-5);
    let water = f.water.as_ref().unwrap();
    let wind = upwind(
        &grid,
        radius,
        &height,
        &wet,
        water.hadley_edge(),
        UPWIND_WINDOW,
    );
    let cells = parallel(&grid);
    let lee = cells
        .iter()
        .find(|c| c.0 > 0.6 && sea[c.1] == 0 && height[c.1] == 0.0)
        .unwrap()
        .1;
    assert_eq!((wind.shadow[lee], wind.crest[lee]), (300.0, 300.0));
    let band = band_of(grid.point(lee)[2]);
    // A sea cell at the lee's own `x`: the same scale and band rain.
    let open = sea_twin(&grid, &sea, lee);
    let rain = precipitation(
        &f,
        &grid,
        radius,
        &height,
        &sea,
        &sea_distance(&grid, radius, &sea),
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    let distance = distance_to(&grid, radius, &wet, None);
    let decay = inland_decay(Metre(f64::from(distance[lee])));
    let rise = local_rise(&grid, radius, &height, BASE_RADIUS)[lee];
    let air = f.air.partial_pressures();
    for step in [0, 5] {
        let weight = |crest: f64| {
            // Every band's sea row is 288 K: the band's own row is the
            // interpolated one.
            let (t, p) = moist_ascent(
                &air,
                f.profile.sea(band, step),
                f.pressure,
                f.gravity,
                Metre(crest),
            );
            let reach = LEE_FACTOR * saturation_scale_height(&air, t, p, f.gravity).0;
            decay * relief_weight(Metre(f64::from(rise)), Metre(300.0), Metre(reach))
        };
        let got = f64::from(rain.at(step, lee)) / f64::from(rain.at(step, open));
        let (hill, range) = (weight(300.0), weight(4000.0));
        assert!(
            (got - hill).abs() <= 1e-3 * hill,
            "step {step}: {got} against {hill}"
        );
        assert!(
            (got - range).abs() > 1e-2 * range,
            "step {step}: {got} near {range}"
        );
    }
}

/// An engine's rain times each band's area: the totals the scale must
/// keep.
fn targets(grid: &Grid, rain: impl Fn(usize) -> f64) -> [f64; ZONAL_BANDS] {
    let mut area = [0.0; ZONAL_BANDS];
    for k in 0..grid.cell_count() {
        area[band_of(grid.point(k)[2])] += grid.area(k);
    }
    std::array::from_fn(|b| rain(b) * area[b])
}

/// The continuous scale of `q` on `grid` for the engine's `engine`, with
/// the bands that have rain solvable.
fn scale_of(grid: &Grid, q: &[f64], engine: &[f64; ZONAL_BANDS]) -> Scale {
    let n = grid.cell_count();
    let xs: Vec<f64> = (0..n).map(|k| grid.point(k)[2]).collect();
    let bands: Vec<usize> = xs.iter().map(|&x| band_of(x)).collect();
    let areas: Vec<f64> = (0..n).map(|k| grid.area(k)).collect();
    let solvable = std::array::from_fn(|b| engine[b] > 0.0);
    continuous_scale(
        q,
        &xs,
        &bands,
        &areas,
        &targets(grid, |b| engine[b]),
        &solvable,
    )
}

/// The continuous scale keeps every band of its runs to rounding: the
/// nodes solve the band totals exactly, so the area sums in f64 match
/// the engine's within 1e-9 (a test tolerance: the f64 summation over
/// a band's cells rounds at ~1e-14, far below it). A dry
/// polar band splits nothing but itself off: the other 35 bands form one
/// run, held constant beyond its outermost centre.
#[test]
fn the_continuous_scale_keeps_each_band() {
    let grid = Grid::new(24);
    let n = grid.cell_count();
    let sea = continent(&grid);
    for dry in [None, Some(0)] {
        let engine: [f64; ZONAL_BANDS] =
            std::array::from_fn(|b| if Some(b) == dry { 0.0 } else { varied(b, 0) });
        // Land drier and uneven with longitude, the sea on the band rain.
        let q: Vec<f64> = (0..n)
            .map(|k| {
                let land = if sea[k] == 0 {
                    0.3 + 0.2 * longitude(&grid, k).sin()
                } else {
                    1.0
                };
                land * band_value(&engine, grid.point(k)[2]).max(0.0)
            })
            .collect();
        let scale = scale_of(&grid, &q, &engine);
        let target = targets(&grid, |b| engine[b]);
        let mut kept = [0.0; ZONAL_BANDS];
        for (k, &weight) in q.iter().enumerate() {
            let (x, b) = (grid.point(k)[2], band_of(grid.point(k)[2]));
            if let Some(s) = scale.at(b, x) {
                assert!(s >= 0.0 && s.is_finite(), "cell {k}: {s}");
                kept[b] += grid.area(k) * weight * s;
            }
        }
        for b in 0..ZONAL_BANDS {
            let first = if dry.is_some() { 1 } else { 0 };
            assert_eq!(scale.run[b], (b >= first).then_some((first, 35)));
            if b >= first {
                assert!(
                    (kept[b] - target[b]).abs() <= 1e-9 * target[b],
                    "band {b}: {} against {}",
                    kept[b],
                    target[b]
                );
            }
        }
    }
}

/// The sea's rain is continuous across the band edges inside a run. On
/// an all-sea world with one land block inside one band, a sea cell's
/// rain is `s(x) P̃(x)`, a function of `x` alone. With fine rows of `x`
/// (four per band, so no row straddles an edge), the slope between the
/// row means across an edge between two bands that have rain is no more
/// than twice the larger of the two slopes beside it, inside the bands.
/// Between two band centres the rain is the product of two linear
/// functions, so its slope changes linearly across the edge and the edge
/// slope lies between its neighbours; the factor 2 covers the rows' mean
/// `x` and the f32 storage. A dry polar band (the engine's polar night)
/// keeps its own factor and leaves the other bands continuous. The scale
/// gives at most 1.00; one factor per band (the whole step falling back
/// on a dry band, as before the runs) gives 5 to 13, at the land block's
/// band, whose factor alone the block raises.
#[test]
fn the_sea_rain_does_not_step_at_band_edges() {
    let grid = Grid::new(48);
    let n = grid.cell_count();
    let block = 20;
    let (lo, hi) = (
        centre(block) - BAND_WIDTH / 2.0,
        centre(block) + BAND_WIDTH / 2.0,
    );
    let sea: Vec<u8> = (0..n)
        .map(|k| {
            let x = grid.point(k)[2];
            u8::from(!(longitude(&grid, k).abs() < 2.5 && x > lo + 0.005 && x < hi - 0.005))
        })
        .collect();
    let rain_of = |b: usize, s: usize| 2e-5 + 1e-5 * (b as f64 / 5.0 + s as f64 / 3.0).sin();
    for dry in [None, Some(0), Some(ZONAL_BANDS - 1)] {
        let f = forcing(
            |_| 288.0,
            |b, s| if Some(b) == dry { 0.0 } else { rain_of(b, s) },
        );
        let rain = precipitation(
            &f,
            &grid,
            RADIUS,
            &vec![0.0; n],
            &sea,
            &sea_distance(&grid, RADIUS, &sea),
            &vec![0.0; grid.cell_count()],
        )
        .unwrap();
        assert_bands_kept(&f, &rain, &grid);
        let rows = 4 * ZONAL_BANDS;
        for step in [0, 6] {
            let (mut sum, mut at, mut count) =
                (vec![0.0; rows], vec![0.0; rows], vec![0usize; rows]);
            for k in (0..n).filter(|&k| sea[k] == 1) {
                let x = grid.point(k)[2];
                let r = (((x + 1.0) / 2.0 * rows as f64).floor() as usize).min(rows - 1);
                sum[r] += f64::from(rain.at(step, k));
                at[r] += x;
                count[r] += 1;
            }
            // The slope between the means of rows `r` and `r + 1` (the
            // cells of a row sit on a few levels of `x`, so the rows'
            // mean `x` is not evenly spaced), None where a row is thin.
            let mean = |v: &[f64], r: usize| v[r] / count[r] as f64;
            let jump = |r: usize| {
                (count[r] >= 10 && count[r + 1] >= 10).then(|| {
                    ((mean(&sum, r + 1) - mean(&sum, r)) / (mean(&at, r + 1) - mean(&at, r))).abs()
                })
            };
            let mut checked = 0;
            for r in (3..rows - 2).step_by(4) {
                let (below, above) = (r / 4, r / 4 + 1);
                if Some(below) == dry || Some(above) == dry {
                    continue;
                }
                let (Some(edge), Some(before), Some(after)) = (jump(r), jump(r - 1), jump(r + 1))
                else {
                    continue;
                };
                let inside = before.max(after);
                assert!(
                    edge <= 2.0 * inside,
                    "dry {dry:?} step {step}: edge {below}|{above} slope {edge} against {inside}"
                );
                checked += 1;
            }
            assert!(checked >= 30);
        }
    }
}

/// Asserts that every band of `scale`'s runs keeps the engine's rain:
/// the area sum of `q × s` within 1e-9 of `P_b A_b` (a test tolerance:
/// the nodes solve the totals exactly, and the f64 sums over a band's
/// cells round at ~1e-14), with a scale finite and not negative.
fn assert_runs_kept(grid: &Grid, q: &[f64], engine: &[f64; ZONAL_BANDS], scale: &Scale) {
    let target = targets(grid, |b| engine[b]);
    let mut kept = [0.0; ZONAL_BANDS];
    for (k, &weight) in q.iter().enumerate() {
        let (x, b) = (grid.point(k)[2], band_of(grid.point(k)[2]));
        if let Some(s) = scale.at(b, x) {
            assert!(s >= 0.0 && s.is_finite(), "cell {k}: {s}");
            kept[b] += grid.area(k) * weight * s;
        }
    }
    for b in (0..ZONAL_BANDS).filter(|&b| scale.run[b].is_some()) {
        assert!(
            (kept[b] - target[b]).abs() <= 1e-9 * target[b],
            "band {b}: {} against {}",
            kept[b],
            target[b]
        );
    }
}

/// A nearly dry band between wet ones needs a negative node to keep its
/// little rain: that band alone is peeled off its run and keeps its own
/// factor, the bands on each side stay continuous (re-solved as two
/// runs), and every band of the runs keeps its rain. A wet band between
/// two dry ones is a run of one band, its scale constant. Every band
/// keeps its rain through `precipitation`.
#[test]
fn a_negative_node_peels_its_band_only() {
    let grid = Grid::new(24);
    let n = grid.cell_count();
    let (lone, thin, dry) = (5, 10, 20);
    let rain_of = |b: usize, _: usize| match b {
        b if b == thin => 1e-9,
        b if b == dry || b == lone - 1 || b == lone + 1 => 0.0,
        _ => 3e-5,
    };
    let engine: [f64; ZONAL_BANDS] = std::array::from_fn(|b| rain_of(b, 0));
    let q: Vec<f64> = (0..n)
        .map(|k| band_value(&engine, grid.point(k)[2]).max(0.0))
        .collect();
    let scale = scale_of(&grid, &q, &engine);
    for b in 0..ZONAL_BANDS {
        let want = match b {
            b if b < lone - 1 => Some((0, lone - 2)),
            b if b == lone => Some((lone, lone)),
            b if b > lone + 1 && b < thin => Some((lone + 2, thin - 1)),
            b if b > thin && b < dry => Some((thin + 1, dry - 1)),
            b if b > dry => Some((dry + 1, ZONAL_BANDS - 1)),
            _ => None,
        };
        assert_eq!(scale.run[b], want, "band {b}");
    }
    assert_runs_kept(&grid, &q, &engine, &scale);
    let f = forcing(|_| 288.0, rain_of);
    let rain = precipitation(
        &f,
        &grid,
        RADIUS,
        &vec![0.0; n],
        &vec![1; n],
        &sea_distance(&grid, RADIUS, &vec![1; n]),
        &vec![0.0; grid.cell_count()],
    )
    .unwrap();
    assert_bands_kept(&f, &rain, &grid);
}

/// A band of a run whose weights all vanish makes its row zero, so the
/// solve meets a zero pivot there: that band alone is peeled off, the
/// bands on each side stay continuous and keep their rain. (In
/// `precipitation` such a band is not in a run, its weight chain having
/// moved past the full weight; the solver still guards the case.)
#[test]
fn a_zero_pivot_peels_its_band_only() {
    let grid = Grid::new(24);
    let empty = 15;
    let engine: [f64; ZONAL_BANDS] = std::array::from_fn(|b| varied(b, 0));
    let q: Vec<f64> = (0..grid.cell_count())
        .map(|k| {
            let x = grid.point(k)[2];
            if band_of(x) == empty {
                0.0
            } else {
                band_value(&engine, x)
            }
        })
        .collect();
    let scale = scale_of(&grid, &q, &engine);
    for b in 0..ZONAL_BANDS {
        let want = match b {
            b if b < empty => Some((0, empty - 1)),
            b if b > empty => Some((empty + 1, ZONAL_BANDS - 1)),
            _ => None,
        };
        assert_eq!(scale.run[b], want, "band {b}");
    }
    assert_runs_kept(&grid, &q, &engine, &scale);
}

/// #1098: the upwind windows, the local rise and the precipitation run on
/// rayon's threads; their bytes do not depend on the thread count. A rough
/// terrain on a small body, so the local rise also walks across the faces'
/// edges and the upwind runs cross land and sea.
#[test]
fn the_rain_does_not_depend_on_the_thread_count() {
    let grid = Grid::new(48);
    let radius = Metre(5.0e5);
    let n = grid.cell_count();
    // Definition: a deterministic rough relief, -1500 to 2500 m.
    let height: Vec<f32> = (0..n)
        .map(|k| ((k as u64).wrapping_mul(2_654_435_761) % 4000) as f32 - 1500.0)
        .collect();
    let sea: Vec<u8> = height.iter().map(|&h| u8::from(h < 0.0)).collect();
    let wet: Vec<bool> = sea.iter().map(|&s| s == 1).collect();
    let surface: Vec<f32> = height.iter().map(|&h| h.max(0.0)).collect();
    let distance = sea_distance(&grid, radius, &sea);
    let f = forcing(|_| 288.0, varied);
    // Seas from 4 K too cold to 4 K too warm.
    let currents: Vec<f32> = (0..n)
        .map(|k| f32::from(sea[k]) * ((k % 9) as f32 - 4.0))
        .collect();
    let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let on = |threads: usize| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| {
                let wind = upwind(&grid, radius, &surface, &wet, Radian(EDGE), UPWIND_WINDOW);
                let rise = local_rise(&grid, radius, &surface, BASE_RADIUS);
                let rain =
                    precipitation(&f, &grid, radius, &height, &sea, &distance, &currents).unwrap();
                (
                    bits(&wind.shadow),
                    bits(&wind.crest),
                    bits(&rise),
                    bits(&rain.flux),
                    bits(&coastal_air(&grid, radius, &sea, &currents)),
                )
            })
    };
    let one = on(1);
    assert!(one.0.iter().any(|&s| f32::from_bits(s) > 0.0), "no shadow");
    assert!(one.2.iter().any(|&r| f32::from_bits(r) > 0.0), "no rise");
    assert!(one.3.iter().any(|&q| f32::from_bits(q) > 0.0), "no rain");
    assert_eq!(one, on(2));
    assert_eq!(one, on(7));
}

#[test]
fn a_cold_sea_dries_itself_and_the_land_beside_it() {
    let grid = Grid::new(64);
    let f = forcing(|_| 288.0, |_, _| 1e-5);
    let n = grid.cell_count();
    let longitude = |k: usize| {
        let [x, y, _] = grid.point(k);
        y.atan2(x).to_degrees()
    };
    // A land from 0 to 60 degrees east; the sea west of it is 3 K cold.
    let sea: Vec<u8> = (0..n)
        .map(|k| u8::from(!(0.0..60.0).contains(&longitude(k))))
        .collect();
    let on = |anomaly: f32| -> Vec<f32> {
        (0..n)
            .map(|k| {
                if (-60.0..0.0).contains(&longitude(k)) {
                    anomaly
                } else {
                    0.0
                }
            })
            .collect()
    };
    let rain = |currents: &[f32]| {
        let distance = sea_distance(&grid, RADIUS, &sea);
        precipitation(&f, &grid, RADIUS, &vec![0.0; n], &sea, &distance, currents).unwrap()
    };
    let (plain, cold, warm) = (rain(&vec![0.0; n]), rain(&on(-3.0)), rain(&on(3.0)));
    // A warm sea adds nothing.
    assert_eq!(plain, warm);
    let (mut coasts, mut past) = (0, 0);
    for k in 0..n {
        let (x, l) = (grid.point(k)[2].abs(), longitude(k));
        let ratio = cold.at(0, k) / plain.at(0, k);
        // EDGE is 0.5 rad, 28.6 degrees.
        if x < 0.35 && (0.0..2.0).contains(&l) {
            assert!(ratio < 0.5, "the coast keeps {ratio}");
            coasts += 1;
        } else if x < 0.35 && (30.0..60.0).contains(&l) {
            assert!(ratio > 1.0, "the rain moves along the band: {ratio}");
        } else if x > 0.62 {
            // The scale is continuous over the bands: a trace of the change
            // passes from band to band.
            assert!((ratio - 1.0).abs() < 0.01, "past the edge: {ratio}");
            past += 1;
        }
    }
    assert!(coasts > 0 && past > 0);
}

#[test]
fn a_turning_planet_dries_the_west_of_its_continent() {
    let grid = Grid::new(64);
    let still = forcing(|_| 288.0, |_, _| 1e-5);
    let mut turning = still.clone();
    turning.rotation = science::units::Day(1.0);
    let (sea, n) = (continent(&grid), grid.cell_count());
    let distance = sea_distance(&grid, RADIUS, &sea);
    let rain = |f: &Forcing| {
        let flat = vec![0.0; n];
        precipitation(f, &grid, RADIUS, &flat, &sea, &distance, &flat).unwrap()
    };
    let (even, sided) = (rain(&still), rain(&turning));
    assert_bands_kept(&turning, &sided, &grid);
    // The two coasts, a radian either side of longitude 0, at 20.5
    // degrees (sin 0.35): clearly drier and clearly wetter than without the turn.
    let change = |coast: f64| {
        let k = (0..n)
            .filter(|&k| sea[k] == 0 && (grid.point(k)[2] - 0.35).abs() < 0.02)
            .min_by(|&a, &b| {
                let off = |k: usize| (longitude(&grid, k) - coast).abs();
                off(a).total_cmp(&off(b))
            })
            .unwrap();
        sided.at(0, k) / even.at(0, k)
    };
    assert!(change(-1.0) < 0.8 && change(1.0) > 1.2);
}

#[test]
fn an_island_has_no_dry_side() {
    // A land of 10 by 10 degrees in the subtropics, 1.1 million km², under the
    // 3 million of a continent: the turn of the planet changes nothing.
    let grid = Grid::new(64);
    let still = forcing(|_| 288.0, |_, _| 1e-5);
    let mut turning = still.clone();
    turning.rotation = science::units::Day(1.0);
    let sea: Vec<u8> = (0..grid.cell_count())
        .map(|k| {
            let latitude = grid.point(k)[2].asin().to_degrees();
            let island =
                (17.0..27.0).contains(&latitude) && longitude(&grid, k).to_degrees().abs() < 5.0;
            u8::from(!island)
        })
        .collect();
    assert!(sea.contains(&0), "an island");
    let distance = sea_distance(&grid, RADIUS, &sea);
    let flat = vec![0.0; sea.len()];
    let rain = |f: &Forcing| precipitation(f, &grid, RADIUS, &flat, &sea, &distance, &flat);
    let (even, sided) = (rain(&still).unwrap(), rain(&turning).unwrap());
    assert!((0..sea.len()).all(|k| even.at(0, k) == sided.at(0, k)));
}
