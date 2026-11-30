//! The census of the coast factor `w / <w>` on 15 km worlds of the
//! reference planets (tier 3): the map's coast weighting has no cap
//! (study 43; `docs/science/surface-temperature.md`, "Where it departs
//! from the science"), so a band with little land can give a large
//! factor to a few cells. This prints, per band, the largest factor of
//! each planet's land and the area-weighted mean (which must be 1).

use regression::references;
use science::units::Metre;
use timeline::{BodyState, ZONAL_BANDS};
use world::Values;
use world::climate::{BAND_WIDTH, coast_factors};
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
                let band = (((grid.point(k)[2] + 1.0) / BAND_WIDTH) as usize).min(ZONAL_BANDS - 1);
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
